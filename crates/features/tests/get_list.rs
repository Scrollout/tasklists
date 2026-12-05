//! Use case: get a list with its tasks (FR-009 to FR-012, FR-014).

use domain::TaskList;
use features::get_list::{GetListError, get_list};
use features::testing::InMemoryTaskListRepository;
use testkit::{SequentialIds, a_list};

#[tokio::test]
async fn us1_06_found_with_tasks_in_position_order() {
    let repo = InMemoryTaskListRepository::new();
    let ids = SequentialIds::with_default_seed();
    let list = a_list().with_tasks(TaskList::MAX_TASKS).build_with(&ids);
    repo.insert(list.clone());
    let found = get_list(&repo, list.id()).await.unwrap();
    assert_eq!(found, list);
    let positions: Vec<usize> = found.tasks().iter().map(|t| t.position().get()).collect();
    let expected: Vec<usize> = (1..=TaskList::MAX_TASKS).collect();
    assert_eq!(positions, expected);
}

#[tokio::test]
async fn us1_12_unknown_list_is_not_found() {
    let repo = InMemoryTaskListRepository::new();
    let unknown = a_list().build().id();
    assert_eq!(
        get_list(&repo, unknown).await,
        Err(GetListError::ListNotFound)
    );
}

#[tokio::test]
async fn us1_15_storage_unavailable() {
    let repo = InMemoryTaskListRepository::new();
    let list = a_list().build();
    repo.insert(list.clone());
    repo.set_available(false);
    assert_eq!(
        get_list(&repo, list.id()).await,
        Err(GetListError::StorageUnavailable)
    );
}
