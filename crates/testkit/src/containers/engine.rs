//! The container engine seam (R6): list containers by label, remove a container by name or ID.
//! `DockerEngine` talks to Docker; `FakeEngine` is an in-memory engine with scripted failures.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock, PoisonError};
use std::time::Duration;

use bollard::Docker;
use bollard::models::ContainerSummaryStateEnum;
use bollard::query_parameters::{
    ListContainersOptionsBuilder, RemoveContainerOptionsBuilder, WaitContainerOptionsBuilder,
};
use futures_util::StreamExt;
use tokio::runtime::{Builder, Runtime};

/// Docker's answer for a name or ID it does not know.
const NOT_FOUND: u16 = 404;
/// Docker's answer when another caller is removing the same container (R13).
const CONFLICT: u16 = 409;
const REMOVAL_IN_PROGRESS: &str = "is already in progress";
/// The longest wait for another caller's removal; after it, the removal counts as failed and
/// the next test run removes the container.
const REMOVAL_WAIT: Duration = Duration::from_secs(30);

/// A container the engine lists.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listed {
    pub id: String,
    /// Name without the leading `/` the Docker API adds.
    pub name: String,
    pub labels: HashMap<String, String>,
    pub running: bool,
}

/// An engine call failed (engine unreachable, call refused).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EngineError(pub String);

impl std::fmt::Display for EngineError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for EngineError {}

/// What cleanup needs from a container engine. Calls block; run them on a thread that is not
/// inside a Tokio runtime.
pub trait Engine: Send + Sync {
    /// Every container, running or not, that has a label named `label_key`.
    ///
    /// # Errors
    /// If the engine fails the call.
    fn list(&self, label_key: &str) -> Result<Vec<Listed>, EngineError>;

    /// Removes a container by name or ID, with its volumes, even if it runs. A name or ID the
    /// engine does not know counts as removed (R4). If another caller is removing the same
    /// container, waits until that removal ends (R13).
    ///
    /// # Errors
    /// If the engine fails the call.
    fn remove(&self, id_or_name: &str) -> Result<(), EngineError>;
}

/// The Docker engine, reached as `DOCKER_HOST` says. The connection and its current-thread
/// runtime are made on the first call.
#[derive(Default)]
pub struct DockerEngine {
    connection: OnceLock<Result<(Runtime, Docker), EngineError>>,
}

impl DockerEngine {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    fn connection(&self) -> Result<&(Runtime, Docker), EngineError> {
        self.connection
            .get_or_init(|| {
                let runtime = Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .map_err(|e| EngineError(format!("cannot start a runtime: {e}")))?;
                let docker = runtime
                    .block_on(async { Docker::connect_with_defaults() })
                    .map_err(|e| EngineError(format!("cannot connect to Docker: {e}")))?;
                Ok((runtime, docker))
            })
            .as_ref()
            .map_err(Clone::clone)
    }
}

impl Engine for DockerEngine {
    fn list(&self, label_key: &str) -> Result<Vec<Listed>, EngineError> {
        let (runtime, docker) = self.connection()?;
        let filters = HashMap::from([("label".to_owned(), vec![label_key.to_owned()])]);
        let options = ListContainersOptionsBuilder::default()
            .all(true)
            .filters(&filters)
            .build();
        let summaries = runtime
            .block_on(docker.list_containers(Some(options)))
            .map_err(|e| EngineError(format!("cannot list containers: {e}")))?;
        Ok(summaries
            .into_iter()
            .filter_map(|summary| {
                let name = summary.names?.into_iter().next()?;
                Some(Listed {
                    id: summary.id?,
                    name: name.trim_start_matches('/').to_owned(),
                    labels: summary.labels.unwrap_or_default(),
                    running: summary.state == Some(ContainerSummaryStateEnum::RUNNING),
                })
            })
            .collect())
    }

    fn remove(&self, id_or_name: &str) -> Result<(), EngineError> {
        let (runtime, docker) = self.connection()?;
        let options = RemoveContainerOptionsBuilder::default()
            .force(true)
            .v(true)
            .build();
        match runtime.block_on(docker.remove_container(id_or_name, Some(options))) {
            Err(e) if status_code(&e) == Some(NOT_FOUND) => Ok(()),
            Err(e)
                if status_code(&e) == Some(CONFLICT)
                    && e.to_string().contains(REMOVAL_IN_PROGRESS) =>
            {
                runtime.block_on(wait_until_removed(docker, id_or_name))
            }
            Err(e) => Err(EngineError(format!("cannot remove {id_or_name}: {e}"))),
            Ok(()) => Ok(()),
        }
    }
}

fn status_code(error: &bollard::errors::Error) -> Option<u16> {
    match error {
        bollard::errors::Error::DockerResponseServerError { status_code, .. } => Some(*status_code),
        _ => None,
    }
}

/// Waits until another caller's removal of the container ends: Docker's `removed` wait
/// condition, at most `REMOVAL_WAIT` (no polling).
async fn wait_until_removed(docker: &Docker, id_or_name: &str) -> Result<(), EngineError> {
    let options = WaitContainerOptionsBuilder::default()
        .condition("removed")
        .build();
    let wait = async {
        let mut answers = std::pin::pin!(docker.wait_container(id_or_name, Some(options)));
        while let Some(answer) = answers.next().await {
            match answer {
                // The wait error carries the exit code of a container that ended, then went.
                Ok(_) | Err(bollard::errors::Error::DockerContainerWaitError { .. }) => {}
                Err(e) if status_code(&e) == Some(NOT_FOUND) => {}
                Err(e) => {
                    return Err(EngineError(format!(
                        "cannot wait for the removal of {id_or_name}: {e}"
                    )));
                }
            }
        }
        Ok(())
    };
    tokio::time::timeout(REMOVAL_WAIT, wait)
        .await
        .unwrap_or_else(|_| {
            Err(EngineError(format!(
                "the removal of {id_or_name} did not end within {REMOVAL_WAIT:?}"
            )))
        })
}

/// An in-memory engine for unit tests. It fails calls as scripted.
#[derive(Default)]
pub struct FakeEngine {
    state: Mutex<FakeState>,
}

#[derive(Default)]
struct FakeState {
    containers: Vec<Listed>,
    next_id: u64,
    list_failures: u32,
    remove_failures: u32,
    fail_every_call: bool,
}

impl FakeEngine {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// An engine that fails every call.
    #[must_use]
    pub fn failing() -> Self {
        let engine = Self::new();
        engine.lock().fail_every_call = true;
        engine
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, FakeState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Adds a running container; returns its ID.
    pub fn add(&self, name: &str, labels: &[(&str, &str)]) -> String {
        let mut state = self.lock();
        state.next_id += 1;
        let id = format!("fake-{:04}", state.next_id);
        state.containers.push(Listed {
            id: id.clone(),
            name: name.to_owned(),
            labels: labels
                .iter()
                .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
                .collect(),
            running: true,
        });
        id
    }

    /// The next `count` list calls fail.
    pub fn fail_lists(&self, count: u32) {
        self.lock().list_failures = count;
    }

    /// The next `count` remove calls fail (the container stays).
    pub fn fail_removes(&self, count: u32) {
        self.lock().remove_failures = count;
    }

    /// Names of the containers the engine holds.
    #[must_use]
    pub fn names(&self) -> Vec<String> {
        self.lock()
            .containers
            .iter()
            .map(|c| c.name.clone())
            .collect()
    }
}

impl Engine for FakeEngine {
    fn list(&self, label_key: &str) -> Result<Vec<Listed>, EngineError> {
        let mut state = self.lock();
        if state.fail_every_call {
            return Err(EngineError("fake engine: every call fails".to_owned()));
        }
        if state.list_failures > 0 {
            state.list_failures -= 1;
            return Err(EngineError("fake engine: list failed".to_owned()));
        }
        Ok(state
            .containers
            .iter()
            .filter(|c| c.labels.contains_key(label_key))
            .cloned()
            .collect())
    }

    fn remove(&self, id_or_name: &str) -> Result<(), EngineError> {
        let mut state = self.lock();
        if state.fail_every_call {
            return Err(EngineError("fake engine: every call fails".to_owned()));
        }
        if state.remove_failures > 0 {
            state.remove_failures -= 1;
            return Err(EngineError(format!(
                "fake engine: cannot remove {id_or_name}"
            )));
        }
        state
            .containers
            .retain(|c| c.id != id_or_name && c.name != id_or_name);
        Ok(())
    }
}
