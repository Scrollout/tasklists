//! Lists and tasks in PostgreSQL: create, read, order, repeats, and invariant I4.

mod common;

use common::{
    Ids, JsonEncoder, count_orphan_tasks, count_tasks_by_list, positions, run, shared_db,
    task_count_column,
};
use domain::ports::{AddTaskOutcome, CreateListOutcome, NewTask, TaskListRepository};
use domain::{ListId, TaskList};
use proptest::prelude::*;
use testkit::{a_list, a_task_title};

fn new_task(ids: &Ids) -> NewTask {
    NewTask {
        id: domain::ports::TaskIdGenerator::next_task_id(&ids.ids),
        title: a_task_title(),
        created_at: ids.now(),
    }
}

async fn create(repo: &repository::PgTaskListRepository, ids: &Ids) -> TaskList {
    let list = a_list().build_with(&ids.ids);
    match repo
        .create_list(list, &ids.write(), &JsonEncoder)
        .await
        .unwrap()
    {
        CreateListOutcome::Created(list) => list,
        other => panic!("expected a created list, got {other:?}"),
    }
}

#[test]
fn us1_01_creates_and_reads_a_list() {
    run(async {
        let db = shared_db().await;
        let repo = db.task_lists();
        let ids = Ids::seeded(101);
        let list = create(&repo, &ids).await;
        assert_eq!(repo.get_list(list.id()).await.unwrap(), Some(list));
    });
}

#[test]
fn us1_07_tasks_are_read_in_position_order() {
    run(async {
        let db = shared_db().await;
        let repo = db.task_lists();
        let ids = Ids::seeded(102);
        let list = create(&repo, &ids).await;
        let mut added = Vec::new();
        for _ in 0..5 {
            match repo
                .add_task(list.id(), new_task(&ids), &ids.write(), &JsonEncoder)
                .await
                .unwrap()
            {
                AddTaskOutcome::Created(task) => added.push(task),
                other => panic!("expected a created task, got {other:?}"),
            }
        }
        let read = repo.get_list(list.id()).await.unwrap().unwrap();
        assert_eq!(read.tasks(), added.as_slice());
        assert_eq!(positions(&db, list.id()).await, vec![1, 2, 3, 4, 5]);
    });
}

#[test]
fn us1_11_repeated_titles_are_separate_rows() {
    run(async {
        let db = shared_db().await;
        let repo = db.task_lists();
        let ids = Ids::seeded(103);
        let list = create(&repo, &ids).await;
        let title = a_task_title();
        for _ in 0..2 {
            let task = NewTask {
                title: title.clone(),
                ..new_task(&ids)
            };
            let outcome = repo
                .add_task(list.id(), task, &ids.write(), &JsonEncoder)
                .await
                .unwrap();
            assert!(matches!(outcome, AddTaskOutcome::Created(_)));
        }
        assert_eq!(count_tasks_by_list(&db, list.id()).await, 2);
        // Repeated list titles are separate lists too (FR-008).
        let twin = a_list()
            .with_title(list.title().clone())
            .build_with(&ids.ids);
        let outcome = repo
            .create_list(twin, &ids.write(), &JsonEncoder)
            .await
            .unwrap();
        assert!(matches!(outcome, CreateListOutcome::Created(_)));
    });
}

#[test]
fn us1_12_unknown_list_reads_as_none() {
    run(async {
        let repo = shared_db().await.task_lists();
        let ids = Ids::seeded(104);
        let unknown = a_list().build_with(&ids.ids).id();
        assert_eq!(repo.get_list(unknown).await.unwrap(), None);
    });
}

#[derive(Debug, Clone)]
enum Op {
    CreateList,
    /// Add to the existing list at this index (modulo the number of lists).
    AddToExisting(usize),
    AddToUnknown,
}

fn op() -> impl Strategy<Value = Op> {
    prop_oneof![
        1 => Just(Op::CreateList),
        4 => any::<usize>().prop_map(Op::AddToExisting),
        1 => Just(Op::AddToUnknown),
    ]
}

/// Longest generated operation sequence.
const MAX_OPS: usize = 30;
/// Cases per property; each case runs against PostgreSQL.
const CASES: u32 = 24;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CASES))]

    /// I4: every task belongs to exactly one existing list; unknown lists store nothing.
    /// I1: each list's task_count equals its number of task rows.
    #[test]
    fn tasks_only_in_existing_lists(
        ops in proptest::collection::vec(op(), 1..=MAX_OPS),
        seed in any::<u64>(),
    ) {
        run(async {
            let db = shared_db().await;
            let repo = db.task_lists();
            let ids = Ids::seeded(seed);
            let mut lists: Vec<ListId> = Vec::new();
            for op in ops {
                match op {
                    Op::CreateList => lists.push(create(&repo, &ids).await.id()),
                    Op::AddToExisting(index) if !lists.is_empty() => {
                        let list = lists[index % lists.len()];
                        let outcome = repo
                            .add_task(list, new_task(&ids), &ids.write(), &JsonEncoder)
                            .await
                            .unwrap();
                        assert!(matches!(
                            outcome,
                            AddTaskOutcome::Created(_) | AddTaskOutcome::ListFull
                        ));
                    }
                    Op::AddToExisting(_) | Op::AddToUnknown => {
                        let unknown = a_list().build_with(&ids.ids).id();
                        let outcome = repo
                            .add_task(unknown, new_task(&ids), &ids.write(), &JsonEncoder)
                            .await
                            .unwrap();
                        assert_eq!(outcome, AddTaskOutcome::NotFound);
                        assert_eq!(count_tasks_by_list(&db, unknown).await, 0);
                    }
                }
            }
            assert_eq!(count_orphan_tasks(&db).await, 0);
            for list in lists {
                assert_eq!(
                    task_count_column(&db, list).await,
                    count_tasks_by_list(&db, list).await
                );
            }
        });
    }
}
