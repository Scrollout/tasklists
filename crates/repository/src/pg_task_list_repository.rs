//! [`TaskListRepository`] on PostgreSQL: one transaction per use case (Principle IV).
//!
//! `add_task` locks the list row, checks `TaskList::can_add` against `task_count`, inserts at
//! `task_count + 1`, and increments `task_count` (research R2), so concurrent adds to one list
//! run one after another and the 100-task limit cannot be raced.

use domain::ports::{
    AddTaskOutcome, CreateListOutcome, NewTask, ResponseEncoder, TaskListRepository, WriteRequest,
};
use domain::{ListId, StorageUnavailable, Task, TaskList};
use sqlx::PgPool;

use crate::idempotency::{self, Claim};
use crate::rows::{self, TaskRow};

/// PostgreSQL task list repository. Cheap to clone (shares the pool).
#[derive(Debug, Clone)]
pub struct PgTaskListRepository {
    pool: PgPool,
}

/// Any database error means nothing was stored or loaded (research R8).
#[allow(clippy::needless_pass_by_value)] // Used as `map_err(storage_unavailable)`.
fn storage_unavailable(_: sqlx::Error) -> StorageUnavailable {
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
}
