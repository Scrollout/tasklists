//! Duplicate submissions (FR-015, research R3; invariant I5) and key expiry.

mod common;

use std::collections::HashMap;
use std::sync::Arc;

use common::{
    Ids, JsonEncoder, STORED_STATUS, count_idempotency_keys, count_task_lists, count_tasks_by_list,
    json, run, shared_db,
};
use domain::ports::{
    AddTaskOutcome, CreateListOutcome, NewTask, ResponseEncoder, TaskIdGenerator,
    TaskListRepository, WriteRequest,
};
use domain::{IdempotencyKey, ListId, TaskList};
use proptest::prelude::*;
use repository::sweeper;
use testkit::{FixedClock, a_fingerprint, a_list, a_task_title};
use time::Duration;

/// Keys per generated batch.
const MAX_KEYS: usize = 5;
/// Deliveries of one key.
const MAX_DELIVERIES: usize = 5;
/// Cases for the concurrent-delivery property.
const CASES: u32 = 16;

#[test]
fn us1_17_same_key_and_body_replays_the_stored_response() {
    run(async {
        let db = shared_db().await;
        let repo = db.task_lists();
        let ids = Ids::seeded(301);
        let list = a_list().build_with(&ids.ids);
        let write = ids.write();
        let CreateListOutcome::Created(created) = repo
            .create_list(list.clone(), &write, &JsonEncoder)
            .await
            .unwrap()
        else {
            panic!("expected a created list");
        };
        // A second delivery carries a different generated list, as a real retry would.
        let retry = a_list().build_with(&ids.ids);
        let CreateListOutcome::Replayed(stored) = repo
            .create_list(retry.clone(), &write, &JsonEncoder)
            .await
            .unwrap()
        else {
            panic!("expected a replay");
        };
        let original = JsonEncoder.encode(&created);
        assert_eq!(stored.status, STORED_STATUS);
        assert_eq!(json(&stored.body), json(&original.body));
        assert_eq!(count_task_lists(&db, &[list.id(), retry.id()]).await, 1);
        assert_eq!(count_idempotency_keys(&db, &[write.key]).await, 1);
    });
}

#[test]
fn us1_16_same_key_adds_one_task() {
    run(async {
        let db = shared_db().await;
        let repo = db.task_lists();
        let ids = Ids::seeded(302);
        let list = a_list().build_with(&ids.ids);
        repo.create_list(list.clone(), &ids.write(), &JsonEncoder)
            .await
            .unwrap();
        let write = ids.write();
        for _ in 0..MAX_DELIVERIES {
            let task = NewTask {
                id: ids.ids.next_task_id(),
                title: a_task_title(),
                created_at: ids.now(),
            };
            let outcome = repo
                .add_task(list.id(), task, &write, &JsonEncoder)
                .await
                .unwrap();
            assert!(matches!(
                outcome,
                AddTaskOutcome::Created(_) | AddTaskOutcome::Replayed(_)
            ));
        }
        assert_eq!(count_tasks_by_list(&db, list.id()).await, 1);
    });
}

#[test]
fn same_key_with_another_body_is_key_reused() {
    run(async {
        let db = shared_db().await;
        let repo = db.task_lists();
        let ids = Ids::seeded(303);
        let first = ids.write();
        let second = ids.write_with_key(first.key);
        repo.create_list(a_list().build_with(&ids.ids), &first, &JsonEncoder)
            .await
            .unwrap();
        let other = a_list().build_with(&ids.ids);
        assert_eq!(
            repo.create_list(other.clone(), &second, &JsonEncoder)
                .await
                .unwrap(),
            CreateListOutcome::KeyReused
        );
        assert_eq!(count_task_lists(&db, &[other.id()]).await, 0);
    });
}

#[test]
fn rejected_requests_leave_no_key_row() {
    run(async {
        let db = shared_db().await;
        let repo = db.task_lists();
        let ids = Ids::seeded(304);
        // Not found.
        let unknown = a_list().build_with(&ids.ids).id();
        let not_found = ids.write();
        let task = NewTask {
            id: ids.ids.next_task_id(),
            title: a_task_title(),
            created_at: ids.now(),
        };
        assert_eq!(
            repo.add_task(unknown, task, &not_found, &JsonEncoder)
                .await
                .unwrap(),
            AddTaskOutcome::NotFound
        );
        // List full.
        let full = a_list().build_with(&ids.ids);
        let full_id = full.id();
        repo.create_list(full, &ids.write(), &JsonEncoder)
            .await
            .unwrap();
        for _ in 0..TaskList::MAX_TASKS {
            let task = NewTask {
                id: ids.ids.next_task_id(),
                title: a_task_title(),
                created_at: ids.now(),
            };
            repo.add_task(full_id, task, &ids.write(), &JsonEncoder)
                .await
                .unwrap();
        }
        let rejected = ids.write();
        let task = NewTask {
            id: ids.ids.next_task_id(),
            title: a_task_title(),
            created_at: ids.now(),
        };
        assert_eq!(
            repo.add_task(full_id, task, &rejected, &JsonEncoder)
                .await
                .unwrap(),
            AddTaskOutcome::ListFull
        );
        assert_eq!(
            count_idempotency_keys(&db, &[not_found.key, rejected.key]).await,
            0
        );
    });
}

#[derive(Debug, Clone)]
struct Delivery {
    key: usize,
    /// Deliveries with the same `variant` carry the same request body.
    variant: bool,
}

fn deliveries() -> impl Strategy<Value = Vec<Delivery>> {
    proptest::collection::vec(1..=MAX_DELIVERIES, 1..=MAX_KEYS).prop_flat_map(|counts| {
        let per_key: Vec<_> = counts
            .into_iter()
            .enumerate()
            .map(|(key, count)| {
                proptest::collection::vec(any::<bool>(), count).prop_map(move |variants| {
                    variants
                        .into_iter()
                        .map(|variant| Delivery { key, variant })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        per_key
            .prop_map(|groups| groups.into_iter().flatten().collect::<Vec<_>>())
            .prop_shuffle()
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CASES))]

    /// I5: each key creates at most one list, however many times and however concurrently it
    /// is delivered; replays return the stored response; changed bodies get `KeyReused`.
    #[test]
    fn each_key_creates_at_most_one_list(batch in deliveries(), seed in any::<u64>()) {
        run(async {
            let db = shared_db().await;
            let repo = db.task_lists();
            let ids = Arc::new(Ids::seeded(seed));
            let keys: Vec<IdempotencyKey> = (0..MAX_KEYS).map(|_| ids.ids.next_key()).collect();
            let bodies: HashMap<(usize, bool), domain::ports::RequestFingerprint> = (0..MAX_KEYS)
                .flat_map(|k| [((k, false), a_fingerprint()), ((k, true), a_fingerprint())])
                .collect();
            let mut handles = Vec::new();
            for delivery in &batch {
                let repo = repo.clone();
                let write = WriteRequest {
                    key: keys[delivery.key],
                    fingerprint: bodies[&(delivery.key, delivery.variant)].clone(),
                    received_at: ids.now(),
                };
                let list = a_list().build_with(&ids.ids);
                let delivery = delivery.clone();
                handles.push(tokio::spawn(async move {
                    let outcome =
                        repo.create_list(list.clone(), &write, &JsonEncoder).await.unwrap();
                    (delivery, list.id(), outcome)
                }));
            }
            let mut results = Vec::new();
            for handle in handles {
                results.push(handle.await.unwrap());
            }
            let mut all_lists: Vec<ListId> = Vec::new();
            for key in 0..MAX_KEYS {
                let of_key: Vec<_> = results.iter().filter(|(d, _, _)| d.key == key).collect();
                if of_key.is_empty() {
                    continue;
                }
                let created: Vec<_> = of_key
                    .iter()
                    .filter(|(_, _, o)| matches!(o, CreateListOutcome::Created(_)))
                    .collect();
                assert_eq!(created.len(), 1, "exactly one delivery per key creates");
                let (winner, _, CreateListOutcome::Created(list)) = created[0] else {
                    unreachable!()
                };
                let stored = JsonEncoder.encode(list);
                for (delivery, _, outcome) in &of_key {
                    match outcome {
                        CreateListOutcome::Created(_) => {}
                        CreateListOutcome::Replayed(response) => {
                            assert_eq!(delivery.variant, winner.variant);
                            assert_eq!(json(&response.body), json(&stored.body));
                        }
                        CreateListOutcome::KeyReused => {
                            assert_ne!(delivery.variant, winner.variant);
                        }
                    }
                }
                all_lists.extend(of_key.iter().map(|(_, id, _)| *id));
            }
            let used = results
                .iter()
                .map(|(d, _, _)| d.key)
                .collect::<std::collections::HashSet<_>>()
                .len();
            assert_eq!(count_task_lists(&db, &all_lists).await, i64::try_from(used).unwrap());
        });
    }
}

/// Distance of the sweeper test's clock before the other tests' instant, so its cutoff never
/// reaches keys written by tests sharing the database.
const SWEEP_TEST_OFFSET: Duration = Duration::days(3650);
/// Key retention under test; mirrors the `IDEMPOTENCY_TTL_HOURS` default.
const TTL: Duration = Duration::hours(24);
/// Batch size under test.
const BATCH: u32 = 2;
/// Expired keys written by the sweeper test (more than one batch).
const EXPIRED_KEYS: usize = 5;

#[test]
fn sweeper_deletes_only_expired_keys_in_batches() {
    run(async {
        let db = shared_db().await;
        let repo = db.task_lists();
        let clock = Arc::new(FixedClock::at(
            testkit::an_instant()
                .checked_sub(SWEEP_TEST_OFFSET)
                .unwrap(),
        ));
        let ids = Ids {
            ids: testkit::SequentialIds::new(305, clock.clone()),
            clock: clock.clone(),
        };
        let now = ids.now();
        let cutoff = now.checked_sub(TTL).unwrap();
        let write_at = |at| {
            let mut write = ids.write();
            write.received_at = at;
            write
        };
        let mut expired = Vec::new();
        for _ in 0..EXPIRED_KEYS {
            let write = write_at(cutoff.checked_sub(Duration::seconds(1)).unwrap());
            repo.create_list(a_list().build_with(&ids.ids), &write, &JsonEncoder)
                .await
                .unwrap();
            expired.push(write.key);
        }
        let mut kept = Vec::new();
        for at in [cutoff, now] {
            let write = write_at(at);
            repo.create_list(a_list().build_with(&ids.ids), &write, &JsonEncoder)
                .await
                .unwrap();
            kept.push(write.key);
        }
        let deleted = sweeper::sweep_batch(&db, cutoff, BATCH).await.unwrap();
        assert_eq!(deleted, u64::from(BATCH));
        let total = sweeper::sweep_expired(&db, clock.as_ref(), TTL, BATCH)
            .await
            .unwrap();
        assert_eq!(total + deleted, u64::try_from(EXPIRED_KEYS).unwrap());
        assert_eq!(count_idempotency_keys(&db, &expired).await, 0);
        assert_eq!(
            count_idempotency_keys(&db, &kept).await,
            i64::try_from(kept.len()).unwrap()
        );
    });
}

/// Setup that makes the stored key row vanish between the conflicting claim and its read.
const VANISHING_ROW_SETUP: &str = include_str!("queries/vanishing_row_setup.sql");
/// A committed key row.
const INSERT_KEY: &str = include_str!("queries/insert_expired_key.sql");

#[test]
fn a_stored_key_deleted_before_the_read_is_claimed_again() {
    run(async {
        let url = common::shared_db_url().await;
        let admin = sqlx::PgPool::connect(&url).await.unwrap();
        sqlx::raw_sql("CREATE DATABASE vanishing_row")
            .execute(&admin)
            .await
            .unwrap();
        let owner_url = format!("{}/vanishing_row", url.strip_suffix("/postgres").unwrap());
        let owner = repository::Database::connect(&common::settings(
            owner_url.clone(),
            common::ACQUIRE_TIMEOUT,
        ))
        .unwrap();
        owner.migrate().await.unwrap();
        let ids = Ids::seeded(306);
        let write = ids.write();
        let owner_pool = sqlx::PgPool::connect(&owner_url).await.unwrap();
        sqlx::raw_sql(VANISHING_ROW_SETUP)
            .execute(&owner_pool)
            .await
            .unwrap();
        sqlx::query(INSERT_KEY)
            .bind(write.key.as_uuid())
            .execute(&owner_pool)
            .await
            .unwrap();
        let app_url = owner_url.replace("postgres:postgres", "vanish_app:vanish");
        let app =
            repository::Database::connect(&common::settings(app_url, common::ACQUIRE_TIMEOUT))
                .unwrap();
        let list = a_list().build_with(&ids.ids);
        let outcome = app
            .task_lists()
            .create_list(list.clone(), &write, &JsonEncoder)
            .await;
        assert!(
            matches!(outcome, Ok(CreateListOutcome::Created(_))),
            "a vanished key row is a new request"
        );
        assert_eq!(count_task_lists(&app, &[list.id()]).await, 1);
    });
}
