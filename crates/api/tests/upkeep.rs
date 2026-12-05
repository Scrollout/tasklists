//! Principle VII: the metrics recorder's upkeep runs on its own, so histogram samples are
//! folded into buckets even when nobody scrapes `/metrics`.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use api::telemetry::{UPKEEP_INTERVAL, run_upkeep};

/// Intervals to advance in the test.
const INTERVALS: u32 = 3;

#[tokio::test(start_paused = true)]
async fn upkeep_runs_every_interval_without_a_scrape() {
    let runs = Arc::new(AtomicUsize::new(0));
    let counter = runs.clone();
    let task = tokio::spawn(run_upkeep(UPKEEP_INTERVAL, move || {
        counter.fetch_add(1, Ordering::SeqCst);
    }));

    // Let the task start, then move the paused clock forward one interval at a time.
    tokio::task::yield_now().await;
    let first = runs.load(Ordering::SeqCst);
    for _ in 0..INTERVALS {
        tokio::time::advance(UPKEEP_INTERVAL + Duration::from_millis(1)).await;
        tokio::task::yield_now().await;
    }

    assert_eq!(
        runs.load(Ordering::SeqCst),
        first + usize::try_from(INTERVALS).unwrap()
    );
    task.abort();
}
