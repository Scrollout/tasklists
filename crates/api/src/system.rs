//! Production implementations of the domain's clock and ID ports.

use domain::ports::{Clock, ListIdGenerator, TaskIdGenerator};
use domain::{ListId, TaskId, Timestamp};
use time::OffsetDateTime;
use uuid::Uuid;

/// Nanoseconds per microsecond: PostgreSQL `timestamptz` keeps microseconds.
const NANOS_PER_MICRO: u32 = 1000;

/// The system clock, truncated to microseconds so stored and returned times are equal.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> Timestamp {
        let now = OffsetDateTime::now_utc();
        let micros = now.nanosecond() / NANOS_PER_MICRO * NANOS_PER_MICRO;
        Timestamp::from_offset_date_time(now.replace_nanosecond(micros).unwrap_or(now))
    }
}

/// List IDs: UUIDv4 from the OS random source (FR-022, research R1).
#[derive(Debug, Clone, Copy, Default)]
pub struct RandomListIds;

impl ListIdGenerator for RandomListIds {
    fn next_list_id(&self) -> ListId {
        ListId::from_uuid(Uuid::new_v4())
    }
}

/// Task IDs: UUIDv7 (constitution default).
#[derive(Debug, Clone, Copy, Default)]
pub struct TimeOrderedTaskIds;

impl TaskIdGenerator for TimeOrderedTaskIds {
    fn next_task_id(&self) -> TaskId {
        TaskId::from_uuid(Uuid::now_v7())
    }
}
