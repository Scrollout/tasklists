//! Storage failures (FR-013, FR-014; research R8): every operation fails fast with
//! `StorageUnavailable`, and nothing from a failed request is stored.

mod common;

use common::{
    ACQUIRE_TIMEOUT, Ids, IsolatedDb, JsonEncoder, count_idempotency_keys, count_task_lists,
    count_tasks_by_list, run,
};
use domain::StorageUnavailable;
use domain::ports::{NewTask, TaskIdGenerator, TaskListRepository};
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
