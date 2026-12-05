//! Invariants I1–I3 on the `TaskList` aggregate (FR-005, FR-010, FR-016, FR-023).

use domain::ports::TaskIdGenerator;
use domain::{TaskList, TaskStatus, Version};
use proptest::prelude::*;
use testkit::{SequentialIds, a_list, a_task_title, an_instant};

/// Adds attempted beyond the limit, so the "list full" path is always reached.
const EXTRA_ADDS: usize = 50;

proptest! {
    #[test]
    fn adds_keep_count_positions_and_limit(
        adds in 0..=TaskList::MAX_TASKS + EXTRA_ADDS,
        seed in any::<u64>(),
    ) {
        let ids = SequentialIds::new(seed, std::sync::Arc::new(testkit::FixedClock::new()));
        let mut list = a_list().build_with(&ids);
        let mut accepted = 0_usize;
        for _ in 0..adds {
            let list_id = list.id();
            if let Ok(task) = list.add_task(ids.next_task_id(), a_task_title(), an_instant()) {
                accepted += 1;
                // New task: open, version 1, at the end.
                prop_assert_eq!(task.status(), TaskStatus::Open);
                prop_assert_eq!(task.version(), Version::INITIAL);
                prop_assert_eq!(task.position().get(), accepted);
                prop_assert_eq!(task.list_id(), list_id);
            } else {
                // ListFull only once the limit is reached.
                prop_assert_eq!(list.tasks().len(), TaskList::MAX_TASKS);
            }
        }
        // I1: count equals accepted adds; I2: never above the limit.
        prop_assert_eq!(list.tasks().len(), adds.min(TaskList::MAX_TASKS));
        prop_assert_eq!(accepted, list.tasks().len());
        // I3: positions are exactly 1..n, in order.
        for (index, task) in list.tasks().iter().enumerate() {
            prop_assert_eq!(task.position().get(), index + 1);
        }
    }

    #[test]
    fn can_add_matches_the_limit(count in 0..=TaskList::MAX_TASKS + EXTRA_ADDS) {
        prop_assert_eq!(TaskList::can_add(count), count < TaskList::MAX_TASKS);
    }
}
