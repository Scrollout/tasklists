//! [`TaskListRepository`] on PostgreSQL: one transaction per use case (Principle IV).
//!
//! `add_task` locks the list row, checks `TaskList::can_add` against `task_count`, inserts at
//! `task_count + 1`, and increments `task_count` (research R2), so concurrent adds to one list
//! run one after another and the 100-task limit cannot be raced.
//!
//! `set_task_status` locks the task row, reads it, and lets the proved `Task::change_status` decide
//! whether the change is stale (002 research R3). A concurrent change of the same row waits on the
//! row lock and then reads the new version, so no update is lost (invariant I7). Storage does not
//! decide: it locks, reads, and writes.

use domain::ports::{
    AddTaskOutcome, CreateListOutcome, NewTask, ResponseEncoder, SetTaskStatusOutcome,
    StatusChange, TaskListRepository, WriteRequest,
};
use domain::{ListId, StorageUnavailable, Task, TaskId, TaskList};
use sqlx::PgPool;

use crate::idempotency::{self, Claim};
use crate::rows::{self, TaskRow};

/// PostgreSQL task list repository. Cheap to clone (shares the pool).
#[derive(Debug, Clone)]
pub struct PgTaskListRepository {
    pool: PgPool,
}

/// Any database error means nothing was stored or loaded (research R8). The cause is logged so
/// operators can tell a lost privilege from an outage; it carries no list ID or title (FR-022).
#[allow(clippy::needless_pass_by_value)] // Used as `map_err(storage_unavailable)`.
fn storage_unavailable(error: sqlx::Error) -> StorageUnavailable {
    tracing::error!(%error, "storage request failed");
    StorageUnavailable
}

impl PgTaskListRepository {
    pub(crate) fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    async fn create_list_tx(
        &self,
        list: TaskList,
        write: &WriteRequest,
        encoder: &dyn ResponseEncoder<TaskList>,
    ) -> Result<CreateListOutcome, sqlx::Error> {
        let mut tx = self.pool.begin().await?;
        match idempotency::claim(&mut tx, write).await? {
            Claim::Replay(response) => return Ok(CreateListOutcome::Replayed(response)),
            Claim::Reused => return Ok(CreateListOutcome::KeyReused),
            Claim::New => {}
        }
        sqlx::query_file!(
            "queries/insert_list.sql",
            list.id().as_uuid(),
            list.title().as_str(),
            list.created_at().as_offset_date_time(),
        )
        .execute(&mut *tx)
        .await?;
        idempotency::complete(&mut tx, write.key, &encoder.encode(&list)).await?;
        tx.commit().await?;
        Ok(CreateListOutcome::Created(list))
    }

    async fn get_list_tx(&self, id: ListId) -> Result<Option<TaskList>, sqlx::Error> {
        let mut tx = self.pool.begin().await?;
        let Some(list) = sqlx::query_file!("queries/select_list.sql", id.as_uuid())
            .fetch_optional(&mut *tx)
            .await?
        else {
            return Ok(None);
        };
        let tasks = sqlx::query_file_as!(TaskRow, "queries/select_tasks_by_list.sql", id.as_uuid())
            .fetch_all(&mut *tx)
            .await?;
        tx.commit().await?;
        rows::list_from_rows(list.id, &list.title, list.created_at, tasks).map(Some)
    }

    async fn add_task_tx(
        &self,
        list_id: ListId,
        new: NewTask,
        write: &WriteRequest,
        encoder: &dyn ResponseEncoder<Task>,
    ) -> Result<AddTaskOutcome, sqlx::Error> {
        let mut tx = self.pool.begin().await?;
        match idempotency::claim(&mut tx, write).await? {
            Claim::Replay(response) => return Ok(AddTaskOutcome::Replayed(response)),
            Claim::Reused => return Ok(AddTaskOutcome::KeyReused),
            Claim::New => {}
        }
        // Rejections return early; dropping the transaction rolls back the key row.
        let Some(locked) = sqlx::query_file!("queries/lock_list_for_add.sql", list_id.as_uuid())
            .fetch_optional(&mut *tx)
            .await?
        else {
            return Ok(AddTaskOutcome::NotFound);
        };
        let task_count = usize::try_from(locked.task_count).unwrap_or(usize::MAX);
        let Ok(position) = TaskList::next_position(task_count) else {
            return Ok(AddTaskOutcome::ListFull);
        };
        let task = Task::new(new.id, list_id, new.title, position, new.created_at);
        sqlx::query_file!(
            "queries/insert_task.sql",
            task.id().as_uuid(),
            list_id.as_uuid(),
            rows::position_column(task.position())?,
            task.title().as_str(),
            task.status().as_str(),
            rows::version_column(task.version())?,
            task.created_at().as_offset_date_time(),
            task.updated_at().as_offset_date_time(),
        )
        .execute(&mut *tx)
        .await?;
        sqlx::query_file!("queries/increment_task_count.sql", list_id.as_uuid())
            .execute(&mut *tx)
            .await?;
        idempotency::complete(&mut tx, write.key, &encoder.encode(&task)).await?;
        tx.commit().await?;
        Ok(AddTaskOutcome::Created(task))
    }

    async fn set_task_status_tx(
        &self,
        list_id: ListId,
        task_id: TaskId,
        change: StatusChange,
        write: &WriteRequest,
        encoder: &dyn ResponseEncoder<Task>,
    ) -> Result<SetTaskStatusOutcome, sqlx::Error> {
        let mut tx = self.pool.begin().await?;
        match idempotency::claim(&mut tx, write).await? {
            Claim::Replay(response) => return Ok(SetTaskStatusOutcome::Replayed(response)),
            Claim::Reused => return Ok(SetTaskStatusOutcome::KeyReused),
            Claim::New => {}
        }
        // Rejections return early; dropping the transaction rolls back the key row.
        // Lock and read, let the proved rule decide, then write (002 research R3, FR-006).
        let Some(row) = sqlx::query_file_as!(
            TaskRow,
            "queries/lock_task_for_status.sql",
            task_id.as_uuid(),
            list_id.as_uuid(),
        )
        .fetch_optional(&mut *tx)
        .await?
        else {
            return Ok(SetTaskStatusOutcome::NotFound);
        };
        let mut task = row.into_task()?;
        // A stale or max-version change leaves `task` as read: that is the current task.
        if task
            .change_status(change.status, change.expected, change.at)
            .is_err()
        {
            return Ok(SetTaskStatusOutcome::Stale(task));
        }
        let updated = sqlx::query_file_as!(
            TaskRow,
            "queries/update_task_status.sql",
            task_id.as_uuid(),
            list_id.as_uuid(),
            task.status().as_str(),
            rows::version_column(task.version())?,
            task.updated_at().as_offset_date_time(),
        )
        .fetch_one(&mut *tx)
        .await?;
        let task = updated.into_task()?;
        idempotency::complete(&mut tx, write.key, &encoder.encode(&task)).await?;
        tx.commit().await?;
        Ok(SetTaskStatusOutcome::Changed(task))
    }
}

impl TaskListRepository for PgTaskListRepository {
    async fn create_list(
        &self,
        list: TaskList,
        write: &WriteRequest,
        encoder: &dyn ResponseEncoder<TaskList>,
    ) -> Result<CreateListOutcome, StorageUnavailable> {
        self.create_list_tx(list, write, encoder)
            .await
            .map_err(storage_unavailable)
    }

    async fn get_list(&self, id: ListId) -> Result<Option<TaskList>, StorageUnavailable> {
        self.get_list_tx(id).await.map_err(storage_unavailable)
    }

    async fn add_task(
        &self,
        list_id: ListId,
        task: NewTask,
        write: &WriteRequest,
        encoder: &dyn ResponseEncoder<Task>,
    ) -> Result<AddTaskOutcome, StorageUnavailable> {
        self.add_task_tx(list_id, task, write, encoder)
            .await
            .map_err(storage_unavailable)
    }

    async fn set_task_status(
        &self,
        list_id: ListId,
        task_id: TaskId,
        change: StatusChange,
        write: &WriteRequest,
        encoder: &dyn ResponseEncoder<Task>,
    ) -> Result<SetTaskStatusOutcome, StorageUnavailable> {
        self.set_task_status_tx(list_id, task_id, change, write, encoder)
            .await
            .map_err(storage_unavailable)
    }
}
