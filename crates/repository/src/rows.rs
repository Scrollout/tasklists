//! Conversions between stored rows and domain types. Stored values that break a domain rule
//! are reported as decode errors (they map to `StorageUnavailable`).

use domain::task::TaskParts;
use domain::{
    InvalidStoredData, ListId, ListTitle, Position, Task, TaskId, TaskList, TaskStatus, TaskTitle,
    Timestamp, Version,
};
use time::OffsetDateTime;
use uuid::Uuid;

fn invalid(reason: &'static str) -> sqlx::Error {
    sqlx::Error::Decode(Box::new(InvalidStoredData(reason)))
}

/// A `tasks` row as read by `select_tasks_by_list.sql`.
pub(crate) struct TaskRow {
    pub id: Uuid,
    pub list_id: Uuid,
    pub position: i16,
    pub title: String,
    pub status: String,
    pub version: i32,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

impl TaskRow {
    pub(crate) fn into_task(self) -> Result<Task, sqlx::Error> {
        let position = usize::try_from(self.position)
            .ok()
            .and_then(Position::new)
            .ok_or_else(|| invalid("task position out of range"))?;
        let version = u32::try_from(self.version)
            .ok()
            .and_then(|v| Version::new(v).ok())
            .ok_or_else(|| invalid("task version out of range"))?;
        Ok(Task::from_parts(TaskParts {
            id: TaskId::from_uuid(self.id),
            list_id: ListId::from_uuid(self.list_id),
            title: TaskTitle::parse(&self.title).map_err(|_| invalid("task title"))?,
            position,
            status: TaskStatus::parse(&self.status).ok_or_else(|| invalid("task status"))?,
            version,
            created_at: Timestamp::from_offset_date_time(self.created_at),
            updated_at: Timestamp::from_offset_date_time(self.updated_at),
        }))
    }
}

pub(crate) fn list_from_rows(
    id: Uuid,
    title: &str,
    created_at: OffsetDateTime,
    tasks: Vec<TaskRow>,
) -> Result<TaskList, sqlx::Error> {
    let tasks = tasks
        .into_iter()
        .map(TaskRow::into_task)
        .collect::<Result<Vec<_>, _>>()?;
    TaskList::restore(
        ListId::from_uuid(id),
        ListTitle::parse(title).map_err(|_| invalid("list title"))?,
        Timestamp::from_offset_date_time(created_at),
        tasks,
    )
    .map_err(|error| sqlx::Error::Decode(Box::new(error)))
}

/// Position as stored (`smallint`).
pub(crate) fn position_column(position: Position) -> Result<i16, sqlx::Error> {
    i16::try_from(position.get()).map_err(|_| invalid("task position out of range"))
}

/// Version as stored (`integer`).
pub(crate) fn version_column(version: Version) -> Result<i32, sqlx::Error> {
    i32::try_from(version.get()).map_err(|_| invalid("task version out of range"))
}
