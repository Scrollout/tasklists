//! Value objects and list restoration: wire names, ranges, UTC time, and the invariants I1–I4
//! checked when a list is rebuilt from storage.

use domain::ports::{ListIdGenerator, TaskIdGenerator};
use domain::{InvalidStoredData, Position, TaskList, TaskStatus};
use testkit::{SequentialIds, a_list, a_task, an_instant};
use time::{Duration, UtcOffset};

/// Tasks in the restored lists below.
const TASKS: usize = 3;
/// Hours east of UTC for the offset test.
const OFFSET_HOURS: i8 = 2;
/// Milliseconds in one second.
const MILLIS_PER_SECOND: i128 = 1_000;

#[test]
fn task_status_wire_names_round_trip() {
    for status in [TaskStatus::Open, TaskStatus::Done] {
        assert_eq!(TaskStatus::parse(status.as_str()), Some(status));
    }
    assert_ne!(TaskStatus::Open.as_str(), TaskStatus::Done.as_str());
    let unknown = format!("{}{}", TaskStatus::Open.as_str(), TaskStatus::Done.as_str());
    assert_eq!(TaskStatus::parse(&unknown), None);
}

#[test]
fn positions_run_from_one_to_the_task_limit() {
    assert_eq!(Position::new(0), None);
    assert_eq!(Position::new(1).map(Position::get), Some(1));
    assert_eq!(
        Position::new(TaskList::MAX_TASKS).map(Position::get),
        Some(TaskList::MAX_TASKS)
    );
    assert_eq!(Position::new(TaskList::MAX_TASKS + 1), None);
}

#[test]
fn ids_wrap_their_uuid() {
    let ids = SequentialIds::with_default_seed();
    let list = ids.next_list_id();
    let task = ids.next_task_id();
    assert_eq!(domain::ListId::from_uuid(list.as_uuid()), list);
    assert_eq!(domain::TaskId::from_uuid(task.as_uuid()), task);
}

#[test]
fn timestamps_are_utc_and_do_arithmetic() {
    let instant = an_instant();
    let offset = UtcOffset::from_hms(OFFSET_HOURS, 0, 0).unwrap();
    let elsewhere = instant.as_offset_date_time().to_offset(offset);
    let converted = domain::Timestamp::from_offset_date_time(elsewhere);
    assert_eq!(converted, instant);
    assert_eq!(converted.as_offset_date_time().offset(), UtcOffset::UTC);

    let later = instant.checked_add(Duration::SECOND).unwrap();
    assert_eq!(later.duration_since(instant), Duration::SECOND);
    assert_eq!(instant.duration_since(later), -Duration::SECOND);
    assert_eq!(later.checked_sub(Duration::SECOND), Some(instant));
    assert_eq!(
        later.unix_timestamp_millis() - instant.unix_timestamp_millis(),
        MILLIS_PER_SECOND
    );
    let last = time::OffsetDateTime::new_utc(time::Date::MAX, time::Time::MIDNIGHT);
    assert_eq!(
        domain::Timestamp::from_offset_date_time(last).checked_add(Duration::DAY),
        None
    );
    let first = time::OffsetDateTime::new_utc(time::Date::MIN, time::Time::MIDNIGHT);
    assert_eq!(
        domain::Timestamp::from_offset_date_time(first).checked_sub(Duration::DAY),
        None
    );
}

#[test]
fn tasks_keep_their_creation_time() {
    let task = a_task().build();
    assert_eq!(task.created_at(), an_instant());
}

#[test]
fn restore_rebuilds_a_valid_list() {
    let list = a_list().with_tasks(TASKS).build();
    let restored = TaskList::restore(
        list.id(),
        list.title().clone(),
        list.created_at(),
        list.tasks().to_vec(),
    );
    assert_eq!(restored, Ok(list));
}

#[test]
fn restore_rejects_more_tasks_than_the_limit() {
    let list = a_list().with_tasks(TaskList::MAX_TASKS).build();
    let mut tasks = list.tasks().to_vec();
    tasks.push(a_task().with_list_id(list.id()).build());
    let restored = TaskList::restore(list.id(), list.title().clone(), list.created_at(), tasks);
    assert!(matches!(restored, Err(InvalidStoredData(_))));
}

#[test]
fn restore_rejects_a_task_of_another_list() {
    let list = a_list().with_tasks(TASKS).build();
    let other = a_list().build();
    let mut tasks = list.tasks().to_vec();
    tasks.push(
        a_task()
            .with_list_id(other.id())
            .with_position(TASKS + 1)
            .build(),
    );
    let restored = TaskList::restore(list.id(), list.title().clone(), list.created_at(), tasks);
    assert!(matches!(restored, Err(InvalidStoredData(_))));
}

#[test]
fn restore_rejects_positions_that_are_not_one_to_n() {
    let list = a_list().with_tasks(TASKS).build();
    let mut tasks = list.tasks().to_vec();
    tasks.swap(0, 1);
    let restored = TaskList::restore(list.id(), list.title().clone(), list.created_at(), tasks);
    assert!(matches!(restored, Err(InvalidStoredData(_))));
}

#[test]
fn restore_accepts_a_full_list() {
    let list = a_list().with_tasks(TaskList::MAX_TASKS).build();
    let restored = TaskList::restore(
        list.id(),
        list.title().clone(),
        list.created_at(),
        list.tasks().to_vec(),
    );
    assert_eq!(restored, Ok(list));
}

#[test]
fn task_mut_finds_only_tasks_of_the_list() {
    let mut list = a_list().with_tasks(TASKS).build();
    let ids: Vec<_> = list.tasks().iter().map(domain::Task::id).collect();
    for id in ids {
        assert_eq!(list.task_mut(id).map(|task| task.id()), Some(id));
    }
    let other = a_task().build();
    assert!(list.task_mut(other.id()).is_none());
}

/// Pins the limit boundary without relying on a property test drawing exactly `MAX_TASKS`.
#[test]
fn a_list_takes_one_more_task_only_below_the_limit() {
    assert!(TaskList::can_add(TaskList::MAX_TASKS - 1));
    assert!(!TaskList::can_add(TaskList::MAX_TASKS));
}
