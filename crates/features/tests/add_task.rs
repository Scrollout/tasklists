//! Use case: add a task (FR-005 to FR-008, FR-012, FR-013, FR-015, FR-023).

use std::sync::Arc;

use domain::ports::ResponseEncoder;
use domain::{ListId, Task, TaskList, TaskStatus, TaskTitle, TitleError, Version};
use features::Written;
use features::add_task::{AddTask, AddTaskError, add_task};
use features::testing::InMemoryTaskListRepository;
use testkit::{DebugEncoder, FixedClock, SequentialIds, a_fingerprint, a_list, task_title_text};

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
            ids: SequentialIds::new(2, clock.clone()),
            clock,
        }
    }

    fn list_with_tasks(&self, count: usize) -> ListId {
        let list = a_list().with_tasks(count).build_with(&self.ids);
        let id = list.id();
        self.repo.insert(list);
        id
    }

    fn command(&self, list_id: ListId, title: &str) -> AddTask {
        AddTask {
            list_id,
            title: title.to_owned(),
            key: self.ids.next_key(),
            fingerprint: a_fingerprint(),
        }
    }

    async fn run(&self, command: AddTask) -> Result<Written<Task>, AddTaskError> {
        add_task(
            &self.repo,
            self.clock.as_ref(),
            &self.ids,
            &DebugEncoder,
            command,
        )
        .await
    }
}

fn created(result: Result<Written<Task>, AddTaskError>) -> Task {
    match result {
        Ok(Written::Created(task)) => task,
        other => panic!("expected a created task, got {other:?}"),
    }
}

#[tokio::test]
async fn us1_05_adds_an_open_task_at_the_end() {
    let fx = Fixture::new();
    let list_id = fx.list_with_tasks(0);
    let first = created(fx.run(fx.command(list_id, &task_title_text())).await);
    let title = task_title_text();
    let second = created(fx.run(fx.command(list_id, &format!(" {title} "))).await);
    assert_eq!(first.position().get(), 1);
    assert_eq!(second.position().get(), 2);
    assert_eq!(second.title().as_str(), title);
    assert_eq!(second.status(), TaskStatus::Open);
    assert_eq!(second.version(), Version::INITIAL);
    assert_eq!(second.list_id(), list_id);
    let stored = fx.repo.get(list_id).unwrap();
    assert_eq!(stored.tasks(), &[first, second]);
}

#[tokio::test]
async fn us1_11_repeated_titles_are_separate_tasks() {
    let fx = Fixture::new();
    let list_id = fx.list_with_tasks(0);
    let title = task_title_text();
    created(fx.run(fx.command(list_id, &title)).await);
    created(fx.run(fx.command(list_id, &title)).await);
    assert_eq!(fx.repo.get(list_id).unwrap().tasks().len(), 2);
}

#[tokio::test]
async fn us1_08_blank_title_is_required() {
    let fx = Fixture::new();
    let list_id = fx.list_with_tasks(0);
    let result = fx.run(fx.command(list_id, " \t ")).await;
    assert_eq!(
        result.unwrap_err(),
        AddTaskError::InvalidTitle(TitleError::Required)
    );
    assert_eq!(fx.repo.get(list_id).unwrap().tasks(), []);
}

#[tokio::test]
async fn us1_09_title_over_the_limit_is_too_long() {
    let fx = Fixture::new();
    let list_id = fx.list_with_tasks(0);
    let title = testkit::title_of_graphemes(TaskTitle::MAX_GRAPHEMES + 1);
    let result = fx.run(fx.command(list_id, &title)).await;
    assert_eq!(
        result.unwrap_err(),
        AddTaskError::InvalidTitle(TitleError::TooLong {
            max: TaskTitle::MAX_GRAPHEMES
        })
    );
    let at_limit = testkit::title_of_graphemes(TaskTitle::MAX_GRAPHEMES);
    created(fx.run(fx.command(list_id, &at_limit)).await);
}

#[tokio::test]
async fn us1_12_unknown_list_is_not_found() {
    let fx = Fixture::new();
    let unknown = a_list().build_with(&fx.ids).id();
    let result = fx.run(fx.command(unknown, &task_title_text())).await;
    assert_eq!(result.unwrap_err(), AddTaskError::ListNotFound);
    assert_eq!(fx.repo.list_count(), 0);
}

#[tokio::test]
async fn us1_21_list_is_full_at_the_limit() {
    let fx = Fixture::new();
    let list_id = fx.list_with_tasks(TaskList::MAX_TASKS - 1);
    let last = created(fx.run(fx.command(list_id, &task_title_text())).await);
    assert_eq!(last.position().get(), TaskList::MAX_TASKS);
    let result = fx.run(fx.command(list_id, &task_title_text())).await;
    assert_eq!(result.unwrap_err(), AddTaskError::ListFull);
    assert_eq!(
        fx.repo.get(list_id).unwrap().tasks().len(),
        TaskList::MAX_TASKS
    );
}

#[tokio::test]
async fn us1_16_replayed_key_adds_one_task() {
    let fx = Fixture::new();
    let list_id = fx.list_with_tasks(0);
    let command = fx.command(list_id, &task_title_text());
    let task = created(fx.run(command.clone()).await);
    let replay = fx.run(command).await.unwrap();
    assert_eq!(replay, Written::Replayed(DebugEncoder.encode(&task)));
    assert_eq!(fx.repo.get(list_id).unwrap().tasks().len(), 1);
}

#[tokio::test]
async fn key_reused_with_another_body_is_rejected() {
    let fx = Fixture::new();
    let list_id = fx.list_with_tasks(0);
    let first = fx.command(list_id, &task_title_text());
    let mut second = fx.command(list_id, &task_title_text());
    second.key = first.key;
    created(fx.run(first).await);
    assert_eq!(fx.run(second).await.unwrap_err(), AddTaskError::KeyReused);
    assert_eq!(fx.repo.get(list_id).unwrap().tasks().len(), 1);
}

#[tokio::test]
async fn us1_13_storage_unavailable_stores_nothing() {
    let fx = Fixture::new();
    let list_id = fx.list_with_tasks(0);
    let command = fx.command(list_id, &task_title_text());
    fx.repo.set_available(false);
    assert_eq!(
        fx.run(command.clone()).await.unwrap_err(),
        AddTaskError::StorageUnavailable
    );
    fx.repo.set_available(true);
    assert_eq!(fx.repo.get(list_id).unwrap().tasks(), []);
    // Resubmitting the same text with the same key stores it once (FR-013, FR-015).
    created(fx.run(command.clone()).await);
    assert!(matches!(fx.run(command).await, Ok(Written::Replayed(_))));
    assert_eq!(fx.repo.get(list_id).unwrap().tasks().len(), 1);
}
