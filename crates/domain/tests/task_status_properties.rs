//! Invariants I7 and I8 on `Task::change_status` (FR-017, FR-018, FR-020; research R4).
//!
//! Several clients read the task and later change its status from the version they read, as
//! browsers do. The model mirrors `NoLostUpdate` and `VersionMatchesHistory` in
//! `formal/Tasklists.tla`.

use std::collections::HashSet;

use domain::{InvalidVersion, StaleVersion, Task, TaskStatus, Version};
use proptest::prelude::*;
use testkit::{a_task, an_instant};
use time::Duration;

/// Most clients sharing one task.
const MAX_CLIENTS: usize = 4;
/// Most steps in one run.
const MAX_STEPS: usize = 60;
/// Most versions a hand-picked stale or future version lies away from the current one.
const MAX_VERSION_OFFSET: u32 = 5;

/// One step by one client.
#[derive(Debug, Clone)]
enum Step {
    /// The client loads the task (page load or reload) and remembers its version.
    Read { client: usize },
    /// The client asks for `status`, based on the version it remembers.
    Change { client: usize, status: TaskStatus },
}

fn status() -> impl Strategy<Value = TaskStatus> {
    prop_oneof![Just(TaskStatus::Open), Just(TaskStatus::Done)]
}

fn step() -> impl Strategy<Value = Step> {
    prop_oneof![
        (0..MAX_CLIENTS).prop_map(|client| Step::Read { client }),
        (0..MAX_CLIENTS, status()).prop_map(|(client, status)| Step::Change { client, status }),
    ]
}

/// A clock tick per step, so each accepted change has its own `updated_at`.
fn tick(step: usize) -> domain::Timestamp {
    let seconds = i64::try_from(step).expect("step count fits in i64");
    an_instant()
        .checked_add(Duration::seconds(seconds))
        .expect("test instants stay in range")
}

proptest! {
    /// I7: no two accepted changes are based on the same version. I8: `version = 1 + accepted
    /// changes`, and no client ever holds a version newer than the task's.
    #[test]
    fn interleaved_fresh_and_stale_changes(steps in prop::collection::vec(step(), 0..=MAX_STEPS)) {
        let mut task = a_task().build();
        // Every client loaded the page once before the run.
        let mut held = [task.version(); MAX_CLIENTS];
        let mut accepted_from: HashSet<Version> = HashSet::new();
        let mut accepted = 0_u32;
        for (index, step) in steps.into_iter().enumerate() {
            match step {
                Step::Read { client } => held[client] = task.version(),
                Step::Change { client, status } => {
                    let before = task.clone();
                    let now = tick(index + 1);
                    if task.change_status(status, held[client], now).is_ok() {
                        prop_assert_eq!(held[client], before.version());
                        prop_assert!(
                            accepted_from.insert(held[client]),
                            "two changes accepted from one version"
                        );
                        accepted += 1;
                        prop_assert_eq!(task.status(), status);
                        prop_assert_eq!(task.updated_at(), now);
                    } else {
                        prop_assert_ne!(held[client], before.version());
                        prop_assert_eq!(
                            &task,
                            &before,
                            "a rejected change leaves the task as it was"
                        );
                    }
                    // Either way the client's page now shows the stored task (FR-018).
                    held[client] = task.version();
                }
            }
            prop_assert_eq!(task.version().get(), 1 + accepted);
            for version in held {
                prop_assert!(version <= task.version(), "a client holds a future version");
            }
        }
    }

    /// Setting the status a task already has is accepted and still bumps the version.
    #[test]
    fn same_status_change_is_accepted_and_versioned(
        status in status(),
        version in 1..=u32::from(u8::MAX),
    ) {
        let mut task = a_task().with_status(status).with_version(version).build();
        let before = task.version();
        task.change_status(status, before, tick(1)).unwrap();
        prop_assert_eq!(task.status(), status);
        prop_assert_eq!(task.version().get(), before.get() + 1);
    }

    /// A version other than the current one, older or newer, is stale.
    #[test]
    fn any_other_version_is_stale(
        status in status(),
        current in 1 + MAX_VERSION_OFFSET..=u32::from(u8::MAX),
        offset in 1..=MAX_VERSION_OFFSET,
        newer in any::<bool>(),
    ) {
        let mut task = a_task().with_version(current).build();
        let before = task.clone();
        let expected = if newer { current + offset } else { current - offset };
        let result = task.change_status(status, Version::new(expected).unwrap(), tick(1));
        prop_assert_eq!(result, Err(StaleVersion));
        prop_assert_eq!(task, before);
    }
}

/// Mark done, then open: each change is based on the version the previous one returned.
#[test]
fn us2_01_03_done_then_open() {
    let mut task: Task = a_task().build();
    task.change_status(TaskStatus::Done, Version::INITIAL, tick(1))
        .unwrap();
    assert_eq!(task.status(), TaskStatus::Done);
    let after_done = task.version();
    task.change_status(TaskStatus::Open, after_done, tick(2))
        .unwrap();
    assert_eq!(task.status(), TaskStatus::Open);
    assert_eq!(task.version().get(), after_done.get() + 1);
}

/// US2-5: changed and changed back; a change from the first version is still rejected.
#[test]
fn us2_05_change_and_change_back_then_stale_change_is_rejected() {
    let mut task: Task = a_task().build();
    let first = task.version();
    task.change_status(TaskStatus::Done, first, tick(1))
        .unwrap();
    task.change_status(TaskStatus::Open, task.version(), tick(2))
        .unwrap();
    assert_eq!(task.status(), TaskStatus::Open);
    assert_eq!(
        task.change_status(TaskStatus::Done, first, tick(3)),
        Err(StaleVersion)
    );
    assert_eq!(task.status(), TaskStatus::Open);
}

/// `Version::next` is one more, and stops at the largest version instead of wrapping.
#[test]
fn next_version_is_one_more_and_never_wraps() {
    assert_eq!(Version::INITIAL.next().map(Version::get), Some(2));
    let before_max = Version::new(Version::MAX.get() - 1).unwrap();
    assert_eq!(before_max.next(), Some(Version::MAX));
    assert_eq!(Version::MAX.next(), None);
}

/// Versions stop at what the `tasks.version` `integer` column holds (data-model `Version`).
#[test]
fn version_range_matches_storage() {
    assert_eq!(i32::try_from(Version::MAX.get()), Ok(i32::MAX));
    assert_eq!(Version::new(Version::MAX.get()), Ok(Version::MAX));
    assert_eq!(Version::new(0), Err(InvalidVersion));
    assert_eq!(Version::new(Version::MAX.get() + 1), Err(InvalidVersion));
    assert_eq!(Version::new(u32::MAX), Err(InvalidVersion));
}
