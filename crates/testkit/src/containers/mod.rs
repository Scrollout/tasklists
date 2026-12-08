//! Test-container cleanup (feature 004): one start wrapper for the `api` and `repository`
//! harnesses. Each test process is an [`Owner`]: it holds a lock file as its in-progress mark,
//! records every container before it asks the engine for it, and removes them at exit, on
//! Ctrl-C or SIGTERM, and removes the containers of owners that ended without cleanup.

mod cleanup;
pub mod engine;
pub mod mark;
mod start;

use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, Once, OnceLock, PoisonError};

use signal_hook::consts::{SIGINT, SIGTERM};
use signal_hook::iterator::Signals;
use testcontainers::core::IntoContainerPort;
use testcontainers::runners::AsyncRunner;
use testcontainers::{ContainerAsync, ImageExt, TestcontainersError};
use testcontainers_modules::postgres::Postgres;

pub use cleanup::{Recorded, Report};
use engine::{DockerEngine, Engine};
use mark::Mark;

/// PostgreSQL image under test (constitution stack: PostgreSQL 18).
const POSTGRES_TAG: &str = "18-alpine";
/// The port PostgreSQL listens on inside the container.
pub const POSTGRES_PORT: u16 = 5432;
/// Label on every test container, valued with the package that started it.
pub const PACKAGE_LABEL: &str = "tasklists.test";
/// Label on every test container, valued with the token of the process that started it.
pub const OWNER_LABEL: &str = "tasklists.test.owner";
/// The exit code of a process ended by a signal: 128 plus the signal number (shell convention).
const SIGNAL_EXIT_BASE: i32 = 128;

/// One container request: the name and labels the container gets.
#[derive(Clone, Debug)]
pub struct Creation {
    pub name: String,
    pub labels: Vec<(String, String)>,
}

/// A test process, for cleanup. Created on the first container request.
pub struct Owner {
    engine: Arc<dyn Engine>,
    lock_dir: PathBuf,
    state: Mutex<State>,
    /// Signaled when a creation finishes (`in_flight` drops).
    idle: Condvar,
    /// The report of the one cleanup; held while it runs, so a second caller waits for it.
    finished: Mutex<Option<Report>>,
}

#[derive(Default)]
struct State {
    mark: Option<Mark>,
    recorded: Vec<Recorded>,
    next: u64,
    /// Creations sent to the engine, not yet finished (FR-002).
    in_flight: u32,
    /// Ctrl-C or SIGTERM arrived: no new creation (FR-002).
    closing: bool,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Owner {
    #[must_use]
    pub fn new(engine: Arc<dyn Engine>, lock_dir: PathBuf) -> Self {
        Self {
            engine,
            lock_dir,
            state: Mutex::new(State::default()),
            idle: Condvar::new(),
            finished: Mutex::new(None),
        }
    }

    /// Records a container before the engine is asked for it. The first request takes the
    /// lock file and waits for it (the mark is `ok` before the first creation). Returns
    /// `None` once the owner is closing.
    ///
    /// # Panics
    /// If the lock file cannot be created or locked.
    pub fn begin_creation(&self) -> Option<Creation> {
        let mut state = lock(&self.state);
        if state.closing {
            return None;
        }
        if state.mark.is_none() {
            let mark = Mark::acquire(&self.lock_dir).expect("cannot take the test lock file");
            state.mark = Some(mark);
        }
        let token = state.mark.as_ref().map(|m| m.token().to_owned())?;
        state.next += 1;
        let name = format!("tasklists-test-{token}-{}", state.next);
        state.recorded.push(Recorded {
            name: name.clone(),
            id: None,
        });
        state.in_flight += 1;
        Some(Creation {
            name,
            labels: vec![(OWNER_LABEL.to_owned(), token)],
        })
    }

    /// The engine answered the request: records the ID (none if the creation failed).
    pub fn finish_creation(&self, creation: &Creation, id: Option<String>) {
        let mut state = lock(&self.state);
        if let Some(recorded) = state.recorded.iter_mut().find(|r| r.name == creation.name) {
            recorded.id = id;
        }
        state.in_flight -= 1;
        self.idle.notify_all();
    }

    /// Ctrl-C or SIGTERM: no new creation.
    pub fn request_close(&self) {
        lock(&self.state).closing = true;
    }

    /// Waits until the creations in progress finished (no sleeps: a condition variable), then
    /// removes this owner's containers and those of ended owners, and deletes the lock file.
    /// A second call waits for the first and returns its report.
    ///
    /// # Panics
    /// Never in practice: the locks are not poisoned.
    pub fn finish_close(&self) -> Report {
        let mut finished = lock(&self.finished);
        if let Some(report) = finished.as_ref() {
            return report.clone();
        }
        let (mark, recorded) = {
            let mut state = lock(&self.state);
            state.closing = true;
            while state.in_flight > 0 {
                state = self
                    .idle
                    .wait(state)
                    .unwrap_or_else(PoisonError::into_inner);
            }
            (state.mark.take(), std::mem::take(&mut state.recorded))
        };
        let token = mark.as_ref().map(|m| m.token().to_owned());
        let report = cleanup::run(
            self.engine.as_ref(),
            &self.lock_dir,
            token.as_deref(),
            &recorded,
        );
        if let Some(mark) = mark {
            mark.delete();
        }
        *finished = Some(report.clone());
        report
    }

    /// SIGKILL: nothing runs. The lock is released and the lock file stays, as the kernel
    /// leaves it. For tests.
    pub fn kill(self) {
        drop(lock(&self.state).mark.take());
    }
}

/// Starts a PostgreSQL test container labeled `tasklists.test=<package>`. With `host_port`, the
/// container port is mapped to that host port (for databases a test stops and restarts).
/// The process removes the container at exit, on Ctrl-C or SIGTERM, or the next test process
/// does if this one is killed.
///
/// Without `host_port`, Docker picks the host port; if that port is in use, the start is tried
/// again with a new container, up to `START_ATTEMPTS` times (research R12). Each attempt is
/// recorded and cleaned up like any container.
///
/// # Panics
/// If the container does not start, or the test run is closing.
pub async fn start_postgres(package: &str, host_port: Option<u16>) -> ContainerAsync<Postgres> {
    let started = match host_port {
        Some(_) => start_once(package, host_port).await,
        None => start::retry_on_port_conflict(|| start_once(package, host_port)).await,
    };
    started.expect("the test container did not start")
}

/// One start attempt: a new recorded name, then the container.
async fn start_once(
    package: &str,
    host_port: Option<u16>,
) -> Result<ContainerAsync<Postgres>, TestcontainersError> {
    let owner = owner();
    let creation = owner
        .begin_creation()
        .expect("the test run is closing: no new container");
    let mut request = Postgres::default()
        .with_tag(POSTGRES_TAG)
        .with_label(PACKAGE_LABEL, package)
        .with_container_name(&creation.name);
    for (key, value) in &creation.labels {
        request = request.with_label(key, value);
    }
    if let Some(port) = host_port {
        request = request.with_mapped_port(port, POSTGRES_PORT.tcp());
    }
    let started = request.start().await;
    owner.finish_creation(&creation, started.as_ref().ok().map(|c| c.id().to_owned()));
    started
}

static ENGINE_OVERRIDE: Mutex<Option<Arc<dyn Engine>>> = Mutex::new(None);

/// Makes cleanup use `engine` instead of Docker. Call before the first container starts.
/// Used by the child process of the cleanup tests, which injects a failing engine (FR-005).
pub fn use_engine(engine: Arc<dyn Engine>) {
    *lock(&ENGINE_OVERRIDE) = Some(engine);
}

/// The engine cleanup uses: the one from [`use_engine`], else Docker.
fn engine() -> Arc<dyn Engine> {
    let overridden = lock(&ENGINE_OVERRIDE).clone();
    overridden.unwrap_or_else(|| Arc::new(DockerEngine::new()))
}

/// The owner of this process. The first call also registers the exit handler and the signal
/// thread.
fn owner() -> Arc<Owner> {
    static OWNER: OnceLock<Arc<Owner>> = OnceLock::new();
    static HOOKS: Once = Once::new();
    let owner = OWNER
        .get_or_init(|| Arc::new(Owner::new(engine(), mark::default_lock_dir())))
        .clone();
    HOOKS.call_once(|| {
        register_exit_handler();
        spawn_signal_thread(owner.clone());
    });
    owner
}

/// The owner at exit, for [`at_exit`], which cannot capture.
static EXITING_OWNER: OnceLock<Arc<Owner>> = OnceLock::new();

/// Registers [`at_exit`] with the C library. This is the only `unsafe` in the workspace
/// outside Verus (constitution v3.10.0).
#[allow(unsafe_code)]
fn register_exit_handler() {
    // SAFETY: `atexit` only stores the function pointer. `at_exit` is `extern "C"`, takes no
    // arguments, and never unwinds: it catches panics.
    let status = unsafe { libc::atexit(at_exit) };
    assert_eq!(status, 0, "atexit failed to register the cleanup handler");
}

/// Runs when the process exits (`main` returns, or `std::process::exit`), also after failed or
/// panicked tests. The Docker calls run on a new thread, outside any Tokio runtime (R5).
extern "C" fn at_exit() {
    let _ = std::panic::catch_unwind(|| {
        if let Some(owner) = EXITING_OWNER.get().cloned() {
            let _ = std::thread::spawn(move || owner.finish_close()).join();
        }
    });
}

/// Ctrl-C and SIGTERM (FR-002): no new creation, wait for those in progress, clean up, then
/// end the process as the signal would have.
fn spawn_signal_thread(owner: Arc<Owner>) {
    let _ = EXITING_OWNER.set(owner.clone());
    let mut signals = Signals::new([SIGINT, SIGTERM]).expect("cannot watch SIGINT and SIGTERM");
    std::thread::spawn(move || {
        if let Some(signal) = signals.forever().next() {
            owner.request_close();
            owner.finish_close();
            let _ = signal_hook::low_level::emulate_default_handler(signal);
            std::process::exit(SIGNAL_EXIT_BASE + signal);
        }
    });
}
