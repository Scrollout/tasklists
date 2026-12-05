//! Storage failures are logged with their cause (research R8, constitution VIII) and without the
//! list ID (FR-022). Own test binary: a thread-local subscriber must not race other tests that
//! hit the same `tracing` call sites without one.

mod common;

use common::{ACQUIRE_TIMEOUT, Ids, IsolatedDb, run};
use domain::StorageUnavailable;
use domain::ports::TaskListRepository;
use testkit::a_list;

/// Extra time allowed beyond the acquire timeout for the error to surface.
const MARGIN: std::time::Duration = std::time::Duration::from_secs(3);

/// A `MakeWriter` that appends every log line to a shared buffer.
#[derive(Clone, Default)]
struct LogBuffer(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);

impl std::io::Write for LogBuffer {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl LogBuffer {
    fn text(&self) -> String {
        String::from_utf8_lossy(&self.0.lock().unwrap()).into_owned()
    }
}

#[test]
fn storage_failure_is_logged_with_its_cause_but_without_the_list_id() {
    run(async {
        let isolated = IsolatedDb::start().await;
        let repo = isolated.db.task_lists();
        let ids = Ids::seeded(403);
        let list = a_list().build_with(&ids.ids);
        isolated.stop().await;

        let logs = LogBuffer::default();
        let subscriber = tracing_subscriber::fmt()
            .with_writer({
                let logs = logs.clone();
                move || logs.clone()
            })
            .finish();
        // The call is awaited on this thread, so a thread-local default sees its log line.
        let _guard = tracing::subscriber::set_default(subscriber);
        let read = tokio::time::timeout(ACQUIRE_TIMEOUT + MARGIN, repo.get_list(list.id())).await;
        assert_eq!(
            read.expect("fails within the acquire timeout"),
            Err(StorageUnavailable)
        );

        let text = logs.text();
        assert!(
            text.contains("storage request failed"),
            "no cause logged: {text}"
        );
        assert!(text.contains("ERROR"), "wrong level: {text}");
        assert!(
            !text.contains(&list.id().to_string()),
            "list ID in the log: {text}"
        );
        isolated.restart().await;
    });
}
