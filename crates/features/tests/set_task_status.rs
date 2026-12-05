//! Use case: mark a task done or open (FR-017 to FR-020; research R4).

use std::sync::Arc;

use domain::ports::{Clock, ListIdGenerator, ResponseEncoder, TaskIdGenerator};
use domain::{ListId, Task, TaskStatus, Version};
use features::Written;
use features::set_task_status::{SetTaskStatus, SetTaskStatusError, set_task_status};
use features::testing::InMemoryTaskListRepository;
use testkit::{DebugEncoder, FixedClock, SequentialIds, a_fingerprint, a_list};
use time::Duration;

struct Fixture {
    repo: InMemoryTaskListRepository,
    clock: Arc<FixedClock>,
    ids: SequentialIds,
}

impl Fixture {
    fn new() -> Self {
        let clock = Arc::new(FixedClock::new());
        Self {
            repo: InMemoryTaskListRepository::new(),
            ids: SequentialIds::new(3, clock.clone()),
            clock,
        }
    }

    /// A stored list with one open task at version 1.
    fn task(&self) -> Task {
        let list = a_list().with_tasks(1).build_with(&self.ids);
        let task = list.tasks()[0].clone();
        self.repo.insert(list);
        task
    }

    fn stored(&self, task: &Task) -> Task {
        self.repo
            .get(task.list_id())
            .unwrap()
            .tasks()
            .iter()
            .find(|stored| stored.id() == task.id())
            .unwrap()
            .clone()
    }

    fn command(&self, task: &Task, status: TaskStatus, expected: Version) -> SetTaskStatus {
        SetTaskStatus {
            list_id: task.list_id(),
            task_id: task.id(),
            status,
            expected,
            key: self.ids.next_key(),
            fingerprint: a_fingerprint(),
        }
    }

    async fn run(&self, command: SetTaskStatus) -> Result<Written<Task>, SetTaskStatusError> {
        set_task_status(&self.repo, self.clock.as_ref(), &DebugEncoder, command).await
    }
}

fn changed(result: Result<Written<Task>, SetTaskStatusError>) -> Task {
    match result {
        Ok(Written::Created(task)) => task,
        other => panic!("expected a changed task, got {other:?}"),
    }
}

#[tokio::test]
async fn us2_01_marks_an_open_task_done_in_the_same_position() {
    let fx = Fixture::new();
    let task = fx.task();
    fx.clock.advance(Duration::seconds(1));
    let done = changed(
        fx.run(fx.command(&task, TaskStatus::Done, task.version()))
            .await,
    );
    assert_eq!(done.status(), TaskStatus::Done);
    assert_eq!(done.version().get(), task.version().get() + 1);
    assert_eq!(done.position(), task.position());
    assert_eq!(done.title(), task.title());
    assert_eq!(done.updated_at(), fx.clock.now());
    assert_eq!(fx.stored(&task), done);
}

#[tokio::test]
async fn us2_03_marks_a_done_task_open() {
    let fx = Fixture::new();
    let task = fx.task();
    let done = changed(
        fx.run(fx.command(&task, TaskStatus::Done, task.version()))
            .await,
    );
    let open = changed(
        fx.run(fx.command(&task, TaskStatus::Open, done.version()))
            .await,
    );
    assert_eq!(open.status(), TaskStatus::Open);
    assert_eq!(open.version().get(), done.version().get() + 1);
    assert_eq!(fx.stored(&task), open);
}

#[tokio::test]
async fn us2_04_stale_version_is_rejected_with_the_current_task() {
    let fx = Fixture::new();
    let task = fx.task();
    let first = changed(
        fx.run(fx.command(&task, TaskStatus::Done, task.version()))
            .await,
    );
    let second = fx
        .run(fx.command(&task, TaskStatus::Done, task.version()))
        .await;
    assert_eq!(second, Err(SetTaskStatusError::Stale(first.clone())));
    assert_eq!(fx.stored(&task), first);
}

#[tokio::test]
async fn us2_05_changed_and_changed_back_is_still_stale() {
    let fx = Fixture::new();
    let task = fx.task();
    let done = changed(
        fx.run(fx.command(&task, TaskStatus::Done, task.version()))
            .await,
    );
    let open = changed(
        fx.run(fx.command(&task, TaskStatus::Open, done.version()))
            .await,
    );
    let late = fx
        .run(fx.command(&task, TaskStatus::Done, task.version()))
        .await;
    assert_eq!(late, Err(SetTaskStatusError::Stale(open.clone())));
    assert_eq!(fx.stored(&task).status(), TaskStatus::Open);
}

#[tokio::test]
async fn unknown_task_is_not_found() {
    let fx = Fixture::new();
    let task = fx.task();
    let mut command = fx.command(&task, TaskStatus::Done, task.version());
    command.task_id = fx.ids.next_task_id();
    assert_eq!(fx.run(command).await, Err(SetTaskStatusError::TaskNotFound));
    assert_eq!(fx.stored(&task), task);
}

#[tokio::test]
async fn unknown_list_is_not_found() {
    let fx = Fixture::new();
    let task = fx.task();
    let mut command = fx.command(&task, TaskStatus::Done, task.version());
    command.list_id = fx.ids.next_list_id();
    assert_eq!(fx.run(command).await, Err(SetTaskStatusError::TaskNotFound));
    assert_eq!(fx.stored(&task), task);
}

#[tokio::test]
async fn task_of_another_list_is_not_found() {
    let fx = Fixture::new();
    let task = fx.task();
    let other: ListId = fx.task().list_id();
    let mut command = fx.command(&task, TaskStatus::Done, task.version());
    command.list_id = other;
    assert_eq!(fx.run(command).await, Err(SetTaskStatusError::TaskNotFound));
    assert_eq!(fx.stored(&task), task);
}

#[tokio::test]
async fn replayed_key_changes_once_and_returns_the_stored_response() {
    let fx = Fixture::new();
    let task = fx.task();
    let command = fx.command(&task, TaskStatus::Done, task.version());
    let done = changed(fx.run(command.clone()).await);
    // The response was lost; the browser resends the same request with the same key.
    let replay = fx.run(command).await.unwrap();
    assert_eq!(replay, Written::Replayed(DebugEncoder.encode(&done)));
    assert_eq!(fx.stored(&task), done);
}

#[tokio::test]
async fn key_reused_with_another_body_is_rejected() {
    let fx = Fixture::new();
    let task = fx.task();
    let first = fx.command(&task, TaskStatus::Done, task.version());
    let done = changed(fx.run(first.clone()).await);
    let mut second = fx.command(&task, TaskStatus::Open, done.version());
    second.key = first.key;
    assert_eq!(fx.run(second).await, Err(SetTaskStatusError::KeyReused));
    assert_eq!(fx.stored(&task), done);
}

#[tokio::test]
async fn us2_06_storage_unavailable_keeps_the_previous_status() {
    let fx = Fixture::new();
    let task = fx.task();
    let command = fx.command(&task, TaskStatus::Done, task.version());
    fx.repo.set_available(false);
    assert_eq!(
        fx.run(command.clone()).await,
        Err(SetTaskStatusError::StorageUnavailable)
    );
    fx.repo.set_available(true);
    assert_eq!(fx.stored(&task), task);
    // Trying again with the same key stores the change once (FR-019).
    let done = changed(fx.run(command.clone()).await);
    assert!(matches!(fx.run(command).await, Ok(Written::Replayed(_))));
    assert_eq!(fx.stored(&task), done);
}

#[tokio::test]
async fn task_ids_are_not_confused_across_lists() {
    let fx = Fixture::new();
    let first = fx.task();
    let second = fx.task();
    changed(
        fx.run(fx.command(&first, TaskStatus::Done, first.version()))
            .await,
    );
    assert_eq!(fx.stored(&second), second);
}
