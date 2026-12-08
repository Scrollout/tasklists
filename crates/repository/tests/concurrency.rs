//! Concurrent adds to one list (US1-18, US1-22; invariants I1, I2, I3, I6).

mod common;

use std::sync::Arc;

use common::{
    ACQUIRE_TIMEOUT, Ids, JsonEncoder, TEST_DB_WAIT, count_tasks_by_list, isolated_settings,
    positions, run, shared_db, shared_db_url, task_count_column,
};
use domain::ports::{
    AddTaskOutcome, CreateListOutcome, NewTask, TaskIdGenerator, TaskListRepository,
};
use domain::{ListId, TaskList};
use proptest::prelude::*;
use repository::PgTaskListRepository;
use testkit::{a_list, a_task_title};

/// Most concurrent adds in one batch.
const MAX_CONCURRENT: usize = 20;
/// Adds beyond `MAX_TASKS` in the from-empty race.
const EXTRA_ADDS: usize = MAX_CONCURRENT;
/// Cases for the near-limit property; each case fills a list in PostgreSQL.
const CASES: u32 = 12;

async fn list_with_tasks(repo: &PgTaskListRepository, ids: &Ids, count: usize) -> ListId {
    let list = a_list().build_with(&ids.ids);
    let CreateListOutcome::Created(list) = repo
        .create_list(list, &ids.write(), &JsonEncoder)
        .await
        .unwrap()
    else {
        panic!("expected a created list");
    };
    for _ in 0..count {
        let task = NewTask {
            id: ids.ids.next_task_id(),
            title: a_task_title(),
            created_at: ids.now(),
        };
        let outcome = repo
            .add_task(list.id(), task, &ids.write(), &JsonEncoder)
            .await
            .unwrap();
        assert!(matches!(outcome, AddTaskOutcome::Created(_)));
    }
    list.id()
}

/// Runs `adds` concurrent add-task requests against `list`; returns their outcomes.
async fn concurrent_adds(
    repo: &PgTaskListRepository,
    ids: &Arc<Ids>,
    list: ListId,
    adds: usize,
) -> Vec<AddTaskOutcome> {
    let mut handles = Vec::new();
    for _ in 0..adds {
        let repo = repo.clone();
        let ids = ids.clone();
        let task = NewTask {
            id: ids.ids.next_task_id(),
            title: a_task_title(),
            created_at: ids.now(),
        };
        let write = ids.write();
        handles.push(tokio::spawn(async move {
            repo.add_task(list, task, &write, &JsonEncoder)
                .await
                .unwrap()
        }));
    }
    let mut outcomes = Vec::new();
    for handle in handles {
        outcomes.push(handle.await.unwrap());
    }
    outcomes
}

#[test]
fn us1_18_concurrent_adds_are_each_stored_once() {
    run(async {
        let db = shared_db().await;
        let repo = db.task_lists();
        let ids = Arc::new(Ids::seeded(201));
        for adds in 2..=MAX_CONCURRENT {
            let list = list_with_tasks(&repo, &ids, 0).await;
            let outcomes = concurrent_adds(&repo, &ids, list, adds).await;
            assert!(
                outcomes
                    .iter()
                    .all(|o| matches!(o, AddTaskOutcome::Created(_)))
            );
            let expected: Vec<i64> = (1..=i64::try_from(adds).unwrap()).collect();
            assert_eq!(positions(&db, list).await, expected);
            assert_eq!(
                task_count_column(&db, list).await,
                count_tasks_by_list(&db, list).await
            );
        }
    });
}

#[test]
fn us1_22_concurrent_adds_to_a_list_with_99_tasks_add_exactly_one() {
    run(async {
        let db = shared_db().await;
        let repo = db.task_lists();
        let ids = Arc::new(Ids::seeded(202));
        let list = list_with_tasks(&repo, &ids, TaskList::MAX_TASKS - 1).await;
        let outcomes = concurrent_adds(&repo, &ids, list, MAX_CONCURRENT).await;
        let created = outcomes
            .iter()
            .filter(|o| matches!(o, AddTaskOutcome::Created(_)))
            .count();
        let full = outcomes
            .iter()
            .filter(|o| **o == AddTaskOutcome::ListFull)
            .count();
        assert_eq!(created, 1);
        assert_eq!(full, MAX_CONCURRENT - 1);
        assert_eq!(
            count_tasks_by_list(&db, list).await,
            i64::try_from(TaskList::MAX_TASKS).unwrap()
        );
    });
}

/// Research R2: the list row lock serializes adds, so racing from an empty list stores exactly
/// `MAX_TASKS` tasks at positions 1..=`MAX_TASKS`, and every other add reports a full list.
#[test]
fn concurrent_adds_from_an_empty_list_stop_at_the_limit() {
    run(async {
        let db = shared_db().await;
        let repo = db.task_lists();
        let ids = Arc::new(Ids::seeded(203));
        let list = list_with_tasks(&repo, &ids, 0).await;
        let outcomes = concurrent_adds(&repo, &ids, list, TaskList::MAX_TASKS + EXTRA_ADDS).await;
        let created = outcomes
            .iter()
            .filter(|o| matches!(o, AddTaskOutcome::Created(_)))
            .count();
        let full = outcomes
            .iter()
            .filter(|o| **o == AddTaskOutcome::ListFull)
            .count();
        assert_eq!(created, TaskList::MAX_TASKS);
        assert_eq!(full, EXTRA_ADDS);
        let limit = i64::try_from(TaskList::MAX_TASKS).unwrap();
        assert_eq!(positions(&db, list).await, (1..=limit).collect::<Vec<_>>());
        assert_eq!(task_count_column(&db, list).await, limit);
        assert_eq!(count_tasks_by_list(&db, list).await, limit);
    });
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CASES))]

    /// I6 and I2: N concurrent adds to a list with `MAX − room` tasks → exactly min(N, room)
    /// succeed; I3: positions stay 1..n; I1: task_count matches.
    #[test]
    fn concurrent_adds_near_the_limit(
        room in 0..=MAX_CONCURRENT / 2,
        adds in 1..=MAX_CONCURRENT,
        seed in any::<u64>(),
    ) {
        run(async {
            let db = shared_db().await;
            let repo = db.task_lists();
            let ids = Arc::new(Ids::seeded(seed));
            let list = list_with_tasks(&repo, &ids, TaskList::MAX_TASKS - room).await;
            let outcomes = concurrent_adds(&repo, &ids, list, adds).await;
            let created =
                outcomes.iter().filter(|o| matches!(o, AddTaskOutcome::Created(_))).count();
            assert_eq!(created, adds.min(room));
            let full = outcomes.iter().filter(|o| **o == AddTaskOutcome::ListFull).count();
            assert_eq!(outcomes.len() - created, full);
            let stored = count_tasks_by_list(&db, list).await;
            let expected: Vec<i64> = (1..=stored).collect();
            assert_eq!(positions(&db, list).await, expected);
            assert_eq!(task_count_column(&db, list).await, stored);
        });
    }
}

/// The statement timeout of the current session.
const SHOW_STATEMENT_TIMEOUT: &str = include_str!("queries/show_statement_timeout.sql");

/// US2.2, FR-007 (research R7): the shared pool waits up to `TEST_DB_WAIT` for a connection and
/// a statement; isolated pools keep the product's `ACQUIRE_TIMEOUT`, which the storage-failure
/// tests wait on. Reads the configured bounds; never waits for them.
#[test]
fn us2_02_shared_pool_waits_test_db_wait() {
    run(async {
        let db = shared_db().await;
        assert_eq!(db.pool().options().get_acquire_timeout(), TEST_DB_WAIT);
        let statement_timeout: String = sqlx::query_scalar(SHOW_STATEMENT_TIMEOUT)
            .fetch_one(db.pool())
            .await
            .unwrap();
        assert_eq!(statement_timeout, format!("{}s", TEST_DB_WAIT.as_secs()));
        let isolated = isolated_settings(shared_db_url().await);
        assert_eq!(isolated.acquire_timeout, ACQUIRE_TIMEOUT);
    });
}
