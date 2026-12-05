//! Use case: create a list (FR-001 to FR-004, FR-013, FR-015).

use std::sync::Arc;

use domain::ports::{ResponseEncoder, StoredResponse};
use domain::{ListTitle, TitleError};
use features::Written;
use features::create_list::{CreateList, CreateListError, create_list};
use features::testing::InMemoryTaskListRepository;
use proptest::prelude::*;
use testkit::{
    DebugEncoder, FixedClock, SequentialIds, a_blank_title, a_fingerprint, blank_title,
    list_title_text, too_long_title,
};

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
            ids: SequentialIds::new(1, clock.clone()),
            clock,
        }
    }

    fn command(&self, title: &str) -> CreateList {
        CreateList {
            title: title.to_owned(),
            key: self.ids.next_key(),
            fingerprint: a_fingerprint(),
        }
    }

    async fn run(&self, command: CreateList) -> Result<Written<domain::TaskList>, CreateListError> {
        create_list(
            &self.repo,
            self.clock.as_ref(),
            &self.ids,
            &DebugEncoder,
            command,
        )
        .await
    }
}

#[tokio::test]
async fn us1_01_creates_an_empty_list() {
    let fx = Fixture::new();
    let title = list_title_text();
    let Written::Created(list) = fx.run(fx.command(&title)).await.unwrap() else {
        panic!("expected a created list");
    };
    assert_eq!(list.title().as_str(), title);
    assert_eq!(list.tasks(), []);
    assert_eq!(
        list.created_at(),
        domain::ports::Clock::now(fx.clock.as_ref())
    );
    assert_eq!(fx.repo.get(list.id()), Some(list));
}

#[tokio::test]
async fn us1_02_trims_the_title() {
    let fx = Fixture::new();
    let title = list_title_text();
    let Written::Created(list) = fx.run(fx.command(&format!("  {title}  "))).await.unwrap() else {
        panic!("expected a created list");
    };
    assert_eq!(list.title().as_str(), title);
}

#[tokio::test]
async fn us1_03_blank_title_is_required() {
    let fx = Fixture::new();
    let result = fx.run(fx.command(&a_blank_title())).await;
    assert_eq!(
        result,
        Err(CreateListError::InvalidTitle(TitleError::Required))
    );
    assert_eq!(fx.repo.list_count(), 0);
}

#[tokio::test]
async fn us1_04_title_over_the_limit_is_too_long() {
    let fx = Fixture::new();
    let title = testkit::title_of_graphemes(ListTitle::MAX_GRAPHEMES + 1);
    let result = fx.run(fx.command(&title)).await;
    assert_eq!(
        result,
        Err(CreateListError::InvalidTitle(TitleError::TooLong {
            max: ListTitle::MAX_GRAPHEMES
        }))
    );
    assert_eq!(fx.repo.list_count(), 0);
}

#[tokio::test]
async fn us1_17_replayed_key_creates_one_list() {
    let fx = Fixture::new();
    let command = fx.command(&list_title_text());
    let Written::Created(list) = fx.run(command.clone()).await.unwrap() else {
        panic!("expected a created list");
    };
    let replay = fx.run(command).await.unwrap();
    assert_eq!(replay, Written::Replayed(DebugEncoder.encode(&list)));
    assert_eq!(fx.repo.list_count(), 1);
}

#[tokio::test]
async fn key_reused_with_another_body_is_rejected() {
    let fx = Fixture::new();
    let first = fx.command(&list_title_text());
    let mut second = fx.command(&list_title_text());
    second.key = first.key;
    fx.run(first).await.unwrap();
    assert_eq!(fx.run(second).await, Err(CreateListError::KeyReused));
    assert_eq!(fx.repo.list_count(), 1);
}

#[tokio::test]
async fn us1_14_storage_unavailable_stores_nothing() {
    let fx = Fixture::new();
    fx.repo.set_available(false);
    let command = fx.command(&list_title_text());
    assert_eq!(
        fx.run(command.clone()).await,
        Err(CreateListError::StorageUnavailable)
    );
    fx.repo.set_available(true);
    assert_eq!(fx.repo.list_count(), 0);
    // The same submission succeeds once storage works again (FR-013).
    assert!(matches!(fx.run(command).await, Ok(Written::Created(_))));
    assert_eq!(fx.repo.list_count(), 1);
}

#[tokio::test]
async fn replayed_response_is_the_stored_one() {
    let fx = Fixture::new();
    let command = fx.command(&list_title_text());
    fx.run(command.clone()).await.unwrap();
    let Written::Replayed(StoredResponse { status, .. }) = fx.run(command).await.unwrap() else {
        panic!("expected a replay");
    };
    assert_eq!(status, testkit::ENCODED_STATUS);
}

proptest! {
    #[test]
    fn invalid_titles_never_store(
        raw in prop_oneof![blank_title(), too_long_title(ListTitle::MAX_GRAPHEMES)],
    ) {
        let fx = Fixture::new();
        let runtime = tokio::runtime::Builder::new_current_thread().build().unwrap();
        let result = runtime.block_on(fx.run(fx.command(&raw)));
        prop_assert!(matches!(result, Err(CreateListError::InvalidTitle(_))));
        prop_assert_eq!(fx.repo.list_count(), 0);
    }
}
