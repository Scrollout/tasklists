//! Status changes as a compare-and-set on the task version (US2-4, US2-5, SC-004; research R4;
//! invariants I7, I8).

mod common;

use std::collections::HashMap;
use std::sync::Arc;

use common::{Ids, JsonEncoder, count_idempotency_keys, json, run, shared_db};
use domain::ports::{
    AddTaskOutcome, CreateListOutcome, NewTask, ResponseEncoder, SetTaskStatusOutcome,
    StatusChange, StoredResponse, TaskIdGenerator, TaskListRepository, WriteRequest,
};
use domain::{ListId, Task, TaskStatus, Version};
use proptest::prelude::*;
use repository::PgTaskListRepository;
use testkit::{a_list, a_task_title};

/// SC-004: repeated trials of two concurrent changes from one version.
const TRIALS: usize = 100;
/// Most clients sharing one task in the interleaving property.
const MAX_CLIENTS: usize = 5;
/// Most rounds of concurrent changes in one case.
const MAX_ROUNDS: usize = 8;
/// Cases for the interleaving property; each case runs rounds against PostgreSQL.
const CASES: u32 = 16;
/// Status the HTTP adapter stores for a status change.
const CHANGED_STATUS: u16 = 200;

/// Encodes a changed task as `200` with its ID and version, as the HTTP adapter does.
struct ChangedEncoder;

impl ResponseEncoder<Task> for ChangedEncoder {
    fn encode(&self, task: &Task) -> StoredResponse {
        StoredResponse {
            status: CHANGED_STATUS,
            body: format!(
                "{{\"id\":\"{}\",\"version\":{}}}",
                task.id(),
                task.version().get()
            ),
        }
    }
}

/// A stored list with one open task at version 1.
async fn stored_task(repo: &PgTaskListRepository, ids: &Ids) -> Task {
    let CreateListOutcome::Created(list) = repo
        .create_list(a_list().build_with(&ids.ids), &ids.write(), &JsonEncoder)
        .await
        .unwrap()
    else {
        panic!("expected a created list");
    };
    let task = NewTask {
        id: ids.ids.next_task_id(),
        title: a_task_title(),
        created_at: ids.now(),
    };
    let AddTaskOutcome::Created(task) = repo
        .add_task(list.id(), task, &ids.write(), &JsonEncoder)
        .await
        .unwrap()
    else {
        panic!("expected a created task");
    };
    task
}

fn change(ids: &Ids, status: TaskStatus, expected: Version) -> StatusChange {
    StatusChange {
        status,
        expected,
        at: ids.now(),
    }
}

async fn set(
    repo: &PgTaskListRepository,
    task: &Task,
    change: StatusChange,
    write: &WriteRequest,
) -> SetTaskStatusOutcome {
    repo.set_task_status(task.list_id(), task.id(), change, write, &ChangedEncoder)
        .await
        .unwrap()
}

/// The stored task, read through the port.
async fn read(repo: &PgTaskListRepository, task: &Task) -> Task {
    repo.get_list(task.list_id())
        .await
        .unwrap()
        .unwrap()
        .tasks()
        .iter()
        .find(|stored| stored.id() == task.id())
        .unwrap()
        .clone()
}

fn changed(outcome: SetTaskStatusOutcome) -> Task {
    match outcome {
        SetTaskStatusOutcome::Changed(task) => task,
        other => panic!("expected a changed task, got {other:?}"),
    }
}

#[test]
fn us2_01_compare_and_set_succeeds_from_the_current_version() {
    run(async {
        let db = shared_db().await;
        let repo = db.task_lists();
        let ids = Ids::seeded(401);
        let task = stored_task(&repo, &ids).await;
        let write = ids.write();
        let done = changed(
            set(
                &repo,
                &task,
                change(&ids, TaskStatus::Done, task.version()),
                &write,
            )
            .await,
        );
        assert_eq!(done.status(), TaskStatus::Done);
        assert_eq!(done.version().get(), task.version().get() + 1);
        assert_eq!(done.position(), task.position());
        assert_eq!(read(&repo, &task).await, done);
        assert_eq!(count_idempotency_keys(&db, &[write.key]).await, 1);
    });
}

#[test]
fn us2_04_two_concurrent_changes_from_one_version_store_exactly_one() {
    run(async {
        let db = shared_db().await;
        let repo = db.task_lists();
        let ids = Arc::new(Ids::seeded(402));
        for _ in 0..TRIALS {
            let task = stored_task(&repo, &ids).await;
            let handles: Vec<_> = (0..2)
                .map(|_| {
                    let repo = repo.clone();
                    let task = task.clone();
                    let change = change(&ids, TaskStatus::Done, task.version());
                    let write = ids.write();
                    tokio::spawn(async move { set(&repo, &task, change, &write).await })
                })
                .collect();
            let mut outcomes = Vec::new();
            for handle in handles {
                outcomes.push(handle.await.unwrap());
            }
            let winners: Vec<Task> = outcomes
                .iter()
                .filter_map(|outcome| match outcome {
                    SetTaskStatusOutcome::Changed(task) => Some(task.clone()),
                    _ => None,
                })
                .collect();
            assert_eq!(
                winners.len(),
                1,
                "exactly one change is stored: {outcomes:?}"
            );
            let winner = winners[0].clone();
            assert!(
                outcomes.contains(&SetTaskStatusOutcome::Stale(winner.clone())),
                "the other change is rejected with the current task: {outcomes:?}"
            );
            assert_eq!(read(&repo, &task).await, winner);
        }
    });
}

#[test]
fn us2_05_change_and_change_back_then_a_change_from_the_first_version_is_rejected() {
    run(async {
        let db = shared_db().await;
        let repo = db.task_lists();
        let ids = Ids::seeded(403);
        let task = stored_task(&repo, &ids).await;
        let done = changed(
            set(
                &repo,
                &task,
                change(&ids, TaskStatus::Done, task.version()),
                &ids.write(),
            )
            .await,
        );
        let open = changed(
            set(
                &repo,
                &task,
                change(&ids, TaskStatus::Open, done.version()),
                &ids.write(),
            )
            .await,
        );
        let late = set(
            &repo,
            &task,
            change(&ids, TaskStatus::Done, task.version()),
            &ids.write(),
        )
        .await;
        assert_eq!(late, SetTaskStatusOutcome::Stale(open.clone()));
        assert_eq!(read(&repo, &task).await, open);
    });
}

#[test]
fn replayed_key_after_a_lost_response_returns_the_stored_200() {
    run(async {
        let db = shared_db().await;
        let repo = db.task_lists();
        let ids = Ids::seeded(404);
        let task = stored_task(&repo, &ids).await;
        let write = ids.write();
        let request = change(&ids, TaskStatus::Done, task.version());
        let done = changed(set(&repo, &task, request, &write).await);
        // The response was lost; the same request with the same key comes again.
        let SetTaskStatusOutcome::Replayed(stored) = set(&repo, &task, request, &write).await
        else {
            panic!("expected a replay");
        };
        assert_eq!(stored.status, CHANGED_STATUS);
        assert_eq!(json(&stored.body), json(&ChangedEncoder.encode(&done).body));
        assert_eq!(read(&repo, &task).await, done);
    });
}

#[test]
fn key_reused_with_another_request_is_rejected() {
    run(async {
        let db = shared_db().await;
        let repo = db.task_lists();
        let ids = Ids::seeded(405);
        let task = stored_task(&repo, &ids).await;
        let write = ids.write();
        let done = changed(
            set(
                &repo,
                &task,
                change(&ids, TaskStatus::Done, task.version()),
                &write,
            )
            .await,
        );
        let reused = set(
            &repo,
            &task,
            change(&ids, TaskStatus::Open, done.version()),
            &ids.write_with_key(write.key),
        )
        .await;
        assert_eq!(reused, SetTaskStatusOutcome::KeyReused);
        assert_eq!(read(&repo, &task).await, done);
    });
}

#[test]
fn a_412_leaves_no_key_row() {
    run(async {
        let db = shared_db().await;
        let repo = db.task_lists();
        let ids = Ids::seeded(406);
        let task = stored_task(&repo, &ids).await;
        changed(
            set(
                &repo,
                &task,
                change(&ids, TaskStatus::Done, task.version()),
                &ids.write(),
            )
            .await,
        );
        let stale_write = ids.write();
        let stale = set(
            &repo,
            &task,
            change(&ids, TaskStatus::Done, task.version()),
            &stale_write,
        )
        .await;
        assert!(matches!(stale, SetTaskStatusOutcome::Stale(_)));
        assert_eq!(count_idempotency_keys(&db, &[stale_write.key]).await, 0);
    });
}

#[test]
fn unknown_task_or_list_is_not_found_and_leaves_no_key_row() {
    run(async {
        let db = shared_db().await;
        let repo = db.task_lists();
        let ids = Ids::seeded(407);
        let task = stored_task(&repo, &ids).await;
        let other = stored_task(&repo, &ids).await;
        let unknown_task = ids.ids.next_task_id();
        let unknown_list: ListId = a_list().build_with(&ids.ids).id();
        let targets = [
            (task.list_id(), unknown_task),
            (unknown_list, task.id()),
            (other.list_id(), task.id()),
        ];
        for (list_id, task_id) in targets {
            let write = ids.write();
            let outcome = repo
                .set_task_status(
                    list_id,
                    task_id,
                    change(&ids, TaskStatus::Done, task.version()),
                    &write,
                    &ChangedEncoder,
                )
                .await
                .unwrap();
            assert_eq!(outcome, SetTaskStatusOutcome::NotFound);
            assert_eq!(count_idempotency_keys(&db, &[write.key]).await, 0);
        }
        assert_eq!(read(&repo, &task).await, task);
    });
}

/// One client's request in a round: whether it reloads first, and the status it asks for.
#[derive(Debug, Clone)]
struct Request {
    reload: bool,
    status: TaskStatus,
}

fn status() -> impl Strategy<Value = TaskStatus> {
    prop_oneof![Just(TaskStatus::Open), Just(TaskStatus::Done)]
}

/// Rounds of concurrent requests; each round maps clients to their request.
fn rounds() -> impl Strategy<Value = Vec<HashMap<usize, Request>>> {
    let request = (any::<bool>(), status()).prop_map(|(reload, status)| Request { reload, status });
    prop::collection::vec(
        prop::collection::hash_map(0..MAX_CLIENTS, request, 1..=MAX_CLIENTS),
        1..=MAX_ROUNDS,
    )
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CASES))]

    /// I7: within any interleaving, no two accepted changes are based on the same version.
    /// I8: the stored version is 1 + accepted changes. A rejected client sees the current task.
    #[test]
    fn random_interleavings_never_lose_an_update(rounds in rounds(), seed in any::<u64>()) {
        run(async {
            let db = shared_db().await;
            let repo = db.task_lists();
            let ids = Arc::new(Ids::seeded(seed));
            let task = stored_task(&repo, &ids).await;
            let mut held = [task.version(); MAX_CLIENTS];
            let mut accepted_from: Vec<Version> = Vec::new();
            for round in rounds {
                let mut handles = Vec::new();
                for (client, request) in round {
                    if request.reload {
                        held[client] = read(&repo, &task).await.version();
                    }
                    let repo = repo.clone();
                    let task = task.clone();
                    let change = change(&ids, request.status, held[client]);
                    let write = ids.write();
                    handles.push(tokio::spawn(async move {
                        (client, change.expected, set(&repo, &task, change, &write).await)
                    }));
                }
                for handle in handles {
                    let (client, based_on, outcome) = handle.await.unwrap();
                    match outcome {
                        SetTaskStatusOutcome::Changed(changed) => {
                            assert!(
                                !accepted_from.contains(&based_on),
                                "two changes accepted from version {based_on:?}"
                            );
                            accepted_from.push(based_on);
                            held[client] = changed.version();
                        }
                        SetTaskStatusOutcome::Stale(current) => {
                            assert_ne!(current.version(), based_on);
                            held[client] = current.version();
                        }
                        other => panic!("unexpected outcome {other:?}"),
                    }
                }
            }
            let stored = read(&repo, &task).await;
            let accepted = u32::try_from(accepted_from.len()).unwrap();
            assert_eq!(stored.version().get(), 1 + accepted);
            assert!(held.iter().all(|version| *version <= stored.version()));
        });
    }
}
