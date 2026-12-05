//! In-memory [`TaskListRepository`] with the same outcomes as the PostgreSQL adapter, for
//! use-case and HTTP tests. Enabled by `cfg(test)` or the `testing` Cargo feature.

use std::collections::HashMap;
use std::future::{Future, ready};
use std::sync::{Mutex, MutexGuard, PoisonError};

use domain::ports::{
    AddTaskOutcome, CreateListOutcome, NewTask, RequestFingerprint, ResponseEncoder,
    SetTaskStatusOutcome, StatusChange, StoredResponse, TaskListRepository, WriteRequest,
};
use domain::{IdempotencyKey, ListId, StorageUnavailable, Task, TaskId, TaskList};

#[derive(Debug, Default)]
struct State {
    available: bool,
    lists: HashMap<ListId, TaskList>,
    keys: HashMap<IdempotencyKey, (RequestFingerprint, StoredResponse)>,
}

/// Thread-safe in-memory repository. Each method runs under one lock, like one transaction.
#[derive(Debug)]
pub struct InMemoryTaskListRepository {
    state: Mutex<State>,
}

enum KeyCheck {
    New,
    Replay(StoredResponse),
    Reused,
}

impl InMemoryTaskListRepository {
    /// An empty, available repository.
    #[must_use]
    pub fn new() -> Self {
        Self {
            state: Mutex::new(State {
                available: true,
                ..State::default()
            }),
        }
    }

    /// Simulates storage going down (`false`) or coming back (`true`).
    pub fn set_available(&self, available: bool) {
        self.lock().available = available;
    }

    /// Stores `list` directly, bypassing idempotency (test setup).
    pub fn insert(&self, list: TaskList) {
        self.lock().lists.insert(list.id(), list);
    }

    /// The stored list, if any.
    #[must_use]
    pub fn get(&self, id: ListId) -> Option<TaskList> {
        self.lock().lists.get(&id).cloned()
    }

    /// Number of stored lists.
    #[must_use]
    pub fn list_count(&self) -> usize {
        self.lock().lists.len()
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn open(&self) -> Result<MutexGuard<'_, State>, StorageUnavailable> {
        let state = self.lock();
        if state.available {
            Ok(state)
        } else {
            Err(StorageUnavailable)
        }
    }

    fn check_key(state: &State, write: &WriteRequest) -> KeyCheck {
        match state.keys.get(&write.key) {
            None => KeyCheck::New,
            Some((fingerprint, response)) if *fingerprint == write.fingerprint => {
                KeyCheck::Replay(response.clone())
            }
            Some(_) => KeyCheck::Reused,
        }
    }
}

impl Default for InMemoryTaskListRepository {
    fn default() -> Self {
        Self::new()
    }
}

impl InMemoryTaskListRepository {
    fn create_list_now(
        &self,
        list: TaskList,
        write: &WriteRequest,
        encoder: &dyn ResponseEncoder<TaskList>,
    ) -> Result<CreateListOutcome, StorageUnavailable> {
        let mut state = self.open()?;
        match Self::check_key(&state, write) {
            KeyCheck::Replay(response) => return Ok(CreateListOutcome::Replayed(response)),
            KeyCheck::Reused => return Ok(CreateListOutcome::KeyReused),
            KeyCheck::New => {}
        }
        let response = encoder.encode(&list);
        state
            .keys
            .insert(write.key, (write.fingerprint.clone(), response));
        state.lists.insert(list.id(), list.clone());
        Ok(CreateListOutcome::Created(list))
    }

    fn add_task_now(
        &self,
        list_id: ListId,
        task: NewTask,
        write: &WriteRequest,
        encoder: &dyn ResponseEncoder<Task>,
    ) -> Result<AddTaskOutcome, StorageUnavailable> {
        let mut state = self.open()?;
        match Self::check_key(&state, write) {
            KeyCheck::Replay(response) => return Ok(AddTaskOutcome::Replayed(response)),
            KeyCheck::Reused => return Ok(AddTaskOutcome::KeyReused),
            KeyCheck::New => {}
        }
        let Some(list) = state.lists.get_mut(&list_id) else {
            return Ok(AddTaskOutcome::NotFound);
        };
        let Ok(added) = list.add_task(task.id, task.title, task.created_at) else {
            return Ok(AddTaskOutcome::ListFull);
        };
        let added = added.clone();
        let response = encoder.encode(&added);
        state
            .keys
            .insert(write.key, (write.fingerprint.clone(), response));
        Ok(AddTaskOutcome::Created(added))
    }

    fn set_task_status_now(
        &self,
        list_id: ListId,
        task_id: TaskId,
        change: StatusChange,
        write: &WriteRequest,
        encoder: &dyn ResponseEncoder<Task>,
    ) -> Result<SetTaskStatusOutcome, StorageUnavailable> {
        let mut state = self.open()?;
        match Self::check_key(&state, write) {
            KeyCheck::Replay(response) => return Ok(SetTaskStatusOutcome::Replayed(response)),
            KeyCheck::Reused => return Ok(SetTaskStatusOutcome::KeyReused),
            KeyCheck::New => {}
        }
        let Some(task) = state
            .lists
            .get_mut(&list_id)
            .and_then(|list| list.task_mut(task_id))
        else {
            return Ok(SetTaskStatusOutcome::NotFound);
        };
        if task
            .change_status(change.status, change.expected, change.at)
            .is_err()
        {
            return Ok(SetTaskStatusOutcome::Stale(task.clone()));
        }
        let changed = task.clone();
        let response = encoder.encode(&changed);
        state
            .keys
            .insert(write.key, (write.fingerprint.clone(), response));
        Ok(SetTaskStatusOutcome::Changed(changed))
    }
}

/// Every method completes at once under one lock, like one transaction.
impl TaskListRepository for InMemoryTaskListRepository {
    fn create_list(
        &self,
        list: TaskList,
        write: &WriteRequest,
        encoder: &dyn ResponseEncoder<TaskList>,
    ) -> impl Future<Output = Result<CreateListOutcome, StorageUnavailable>> + Send {
        ready(self.create_list_now(list, write, encoder))
    }

    fn get_list(
        &self,
        id: ListId,
    ) -> impl Future<Output = Result<Option<TaskList>, StorageUnavailable>> + Send {
        ready(self.open().map(|state| state.lists.get(&id).cloned()))
    }

    fn add_task(
        &self,
        list_id: ListId,
        task: NewTask,
        write: &WriteRequest,
        encoder: &dyn ResponseEncoder<Task>,
    ) -> impl Future<Output = Result<AddTaskOutcome, StorageUnavailable>> + Send {
        ready(self.add_task_now(list_id, task, write, encoder))
    }

    fn set_task_status(
        &self,
        list_id: ListId,
        task_id: TaskId,
        change: StatusChange,
        write: &WriteRequest,
        encoder: &dyn ResponseEncoder<Task>,
    ) -> impl Future<Output = Result<SetTaskStatusOutcome, StorageUnavailable>> + Send {
        ready(self.set_task_status_now(list_id, task_id, change, write, encoder))
    }
}
