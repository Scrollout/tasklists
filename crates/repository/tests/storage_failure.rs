//! Storage failures (FR-013, FR-014, FR-019; research R8): every operation fails fast with
//! `StorageUnavailable`, and nothing from a failed request is stored.

mod common;

use common::{
    ACQUIRE_TIMEOUT, Ids, IsolatedDb, JsonEncoder, count_idempotency_keys, count_task_lists,
    count_tasks_by_list, run,
};
use domain::ports::{
    AddTaskOutcome, CreateListOutcome, NewTask, StatusChange, TaskIdGenerator, TaskListRepository,
};
use domain::{StorageUnavailable, TaskStatus};
use testkit::{a_list, a_task_title};

/// Extra time allowed beyond the acquire timeout for the error to surface.
const MARGIN: std::time::Duration = std::time::Duration::from_secs(3);

#[test]
fn us1_13_14_15_database_stopped_then_restarted() {
    run(async {
        let isolated = IsolatedDb::start().await;
        let repo = isolated.db.task_lists();
        let ids = Ids::seeded(401);
        let existing = a_list().build_with(&ids.ids);
        repo.create_list(existing.clone(), &ids.write(), &JsonEncoder)
            .await
            .unwrap();

        isolated.stop().await;

        let bounded = |future| tokio::time::timeout(ACQUIRE_TIMEOUT + MARGIN, future);
        let list = a_list().build_with(&ids.ids);
        let create_write = ids.write();
        let created = bounded(repo.create_list(list.clone(), &create_write, &JsonEncoder)).await;
        assert_eq!(
            created.expect("fails within the acquire timeout"),
            Err(StorageUnavailable)
        );

        let add_write = ids.write();
        let task = NewTask {
            id: ids.ids.next_task_id(),
            title: a_task_title(),
            created_at: ids.now(),
        };
        let added = tokio::time::timeout(
            ACQUIRE_TIMEOUT + MARGIN,
            repo.add_task(existing.id(), task, &add_write, &JsonEncoder),
        )
        .await;
        assert_eq!(
            added.expect("fails within the acquire timeout"),
            Err(StorageUnavailable)
        );

        let read =
            tokio::time::timeout(ACQUIRE_TIMEOUT + MARGIN, repo.get_list(existing.id())).await;
        assert_eq!(
            read.expect("fails within the acquire timeout"),
            Err(StorageUnavailable)
        );

        isolated.restart().await;

        assert_eq!(count_task_lists(&isolated.db, &[list.id()]).await, 0);
        assert_eq!(count_tasks_by_list(&isolated.db, existing.id()).await, 0);
        assert_eq!(
            count_idempotency_keys(&isolated.db, &[create_write.key, add_write.key]).await,
            0
        );
        assert!(repo.get_list(existing.id()).await.unwrap().is_some());
    });
}

#[test]
fn us2_06_status_change_with_database_stopped_keeps_the_status() {
    run(async {
        let isolated = IsolatedDb::start().await;
        let repo = isolated.db.task_lists();
        let ids = Ids::seeded(402);
        let CreateListOutcome::Created(list) = repo
            .create_list(a_list().build_with(&ids.ids), &ids.write(), &JsonEncoder)
            .await
            .unwrap()
        else {
            panic!("expected a created list");
        };
        let new_task = NewTask {
            id: ids.ids.next_task_id(),
            title: a_task_title(),
            created_at: ids.now(),
        };
        let AddTaskOutcome::Created(task) = repo
            .add_task(list.id(), new_task, &ids.write(), &JsonEncoder)
            .await
            .unwrap()
        else {
            panic!("expected a created task");
        };

        isolated.stop().await;

        let write = ids.write();
        let change = StatusChange {
            status: TaskStatus::Done,
            expected: task.version(),
            at: ids.now(),
        };
        let changed = tokio::time::timeout(
            ACQUIRE_TIMEOUT + MARGIN,
            repo.set_task_status(list.id(), task.id(), change, &write, &JsonEncoder),
        )
        .await;
        assert_eq!(
            changed.expect("fails within the acquire timeout"),
            Err(StorageUnavailable)
        );

        isolated.restart().await;

        let stored = repo.get_list(list.id()).await.unwrap().expect("list kept");
        assert_eq!(stored.tasks(), std::slice::from_ref(&task));
        assert_eq!(stored.tasks()[0].status(), TaskStatus::Open);
        assert_eq!(stored.tasks()[0].version(), task.version());
        assert_eq!(count_idempotency_keys(&isolated.db, &[write.key]).await, 0);
    });
}
