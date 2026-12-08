//! The scheduled idempotency-key sweep (US3.3, US3.4; FR-010, FR-011; research R8, R9).
//!
//! `sweeper::run` runs on a paused current-thread runtime, so `tokio::time::advance` drives
//! it tick by tick. Its job runs the real `sweep_expired` through `spawn_blocking` on the
//! shared runtime that owns the pool: a blocking task stops the paused clock from moving on
//! while the database works (R8).

mod common;

use std::any::Any;
use std::future::Future;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use common::{Ids, JsonEncoder, count_idempotency_keys, run, runtime, shared_db};
use domain::IdempotencyKey;
use domain::ports::TaskListRepository;
use repository::{Database, sweeper};
use testkit::{FixedClock, SequentialIds, a_list};
use time::Duration;
use tokio::sync::mpsc;

/// Time between sweeps under test; mirrors the `IDEMPOTENCY_SWEEP_INTERVAL_SECONDS` default.
const INTERVAL: std::time::Duration = std::time::Duration::from_secs(3600);
/// Key retention under test; mirrors the `IDEMPOTENCY_TTL_HOURS` default.
const TTL: Duration = Duration::hours(24);
/// Most rows deleted per statement: below `EXPIRED_KEYS`, so a sweep needs several batches.
const BATCH: u32 = 2;
/// The count of one key that is still stored.
const ONE_KEY: i64 = 1;
/// Expired keys written before each sweep.
const EXPIRED_KEYS: usize = 5;
/// Sweeps the schedule test waits for.
const SWEEPS: u32 = 3;
/// Real-time bound for one sweep (FR-011, R9): equal to `TEST_DB_WAIT`, the shared pool's wait
/// for a connection and a statement.
const SWEEP_BOUND: std::time::Duration = std::time::Duration::from_secs(30);
/// How long before a key's retention ends it was written.
const PAST_RETENTION: Duration = Duration::seconds(1);
/// Distance of each test's clock before the other tests' instant, so its cutoff never reaches
/// keys written by tests sharing the database. The schedule test's cutoff lies after the
/// bound test's keys, never before the schedule test's kept key.
const SCHEDULE_OFFSET: Duration = Duration::days(3650);
const BOUND_OFFSET: Duration = Duration::days(7300);
/// ID seeds, unique per test.
const SCHEDULE_SEED: u64 = 1101;
const BOUND_SEED: u64 = 1102;

/// Held by each test of this file for its whole run (T048, research R17). Under `cargo test` both
/// tests share one database, and the schedule test's cutoff reaches the bound test's keys. Its
/// batch deletes the oldest keys first; if the bound test deletes the same rows at that moment, the
/// batch deletes fewer rows than `BATCH`, and `sweep_expired` stops before the test's own keys.
static ONE_SWEEP_TEST: Mutex<()> = Mutex::new(());

/// Waits until no other test of this file runs; a failed test does not block the other.
fn one_sweep_test() -> MutexGuard<'static, ()> {
    ONE_SWEEP_TEST
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}

/// Test IDs on a clock `offset` before the default test instant.
fn ids(seed: u64, offset: Duration) -> Ids {
    let clock = Arc::new(FixedClock::at(
        testkit::an_instant().checked_sub(offset).unwrap(),
    ));
    Ids {
        ids: SequentialIds::new(seed, clock.clone()),
        clock,
    }
}

/// Writes one list whose idempotency key was received at `ids.now() − age`; returns the key.
async fn key_of_age(db: &Database, ids: &Ids, age: Duration) -> IdempotencyKey {
    let mut write = ids.write();
    write.received_at = ids.now().checked_sub(age).unwrap();
    db.task_lists()
        .create_list(a_list().build_with(&ids.ids), &write, &JsonEncoder)
        .await
        .unwrap();
    write.key
}

/// `EXPIRED_KEYS` keys past their retention.
async fn expired_keys(db: &Database, ids: &Ids) -> Vec<IdempotencyKey> {
    let mut keys = Vec::new();
    for _ in 0..EXPIRED_KEYS {
        keys.push(key_of_age(db, ids, TTL + PAST_RETENTION).await);
    }
    keys
}

/// Runs `future` on the shared runtime from the paused one: a blocking task, so the paused
/// clock does not move on while the database works.
async fn on_shared<F>(future: F) -> F::Output
where
    F: Future + Send + 'static,
    F::Output: Send + 'static,
{
    tokio::task::spawn_blocking(move || runtime().block_on(future))
        .await
        .unwrap()
}

/// [`expired_keys`], written from the paused runtime.
async fn seed_expired(db: &Database, ids: &Arc<Ids>) -> Vec<IdempotencyKey> {
    let (db, ids) = (db.clone(), ids.clone());
    on_shared(async move { expired_keys(&db, &ids).await }).await
}

/// One finished sweep: the paused clock when it ended, or the panic that ended it.
type Sweep = Result<tokio::time::Instant, Box<dyn Any + Send>>;

/// The job `sweeper::run` gets: the real `sweep_expired`, bounded by `SWEEP_BOUND` in real
/// time on the shared runtime, then one report on `done`.
fn sweep_job(
    db: Database,
    clock: Arc<FixedClock>,
    done: mpsc::UnboundedSender<Sweep>,
) -> impl FnMut() -> std::pin::Pin<Box<dyn Future<Output = ()> + Send>> {
    move || {
        let db = db.clone();
        let clock = clock.clone();
        let done = done.clone();
        Box::pin(async move {
            let sweep = tokio::task::spawn_blocking(move || {
                runtime().block_on(async {
                    tokio::time::timeout(
                        SWEEP_BOUND,
                        sweeper::sweep_expired(&db, clock.as_ref(), TTL, BATCH),
                    )
                    .await
                    .unwrap_or_else(|_| {
                        panic!(
                            "idempotency sweep did not finish within {}s",
                            SWEEP_BOUND.as_secs()
                        )
                    })
                    .unwrap()
                })
            })
            .await
            .map(|_| tokio::time::Instant::now())
            .map_err(tokio::task::JoinError::into_panic);
            let _ = done.send(sweep);
        })
    }
}

/// A runtime whose clock moves only by `tokio::time::advance` or when it is idle.
fn paused_runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .start_paused(true)
        .build()
        .unwrap()
}

/// The paused clock when the next sweep ended; a panic in the sweep fails the test with its
/// own message.
async fn next_sweep(done: &mut mpsc::UnboundedReceiver<Sweep>) -> tokio::time::Instant {
    done.recv()
        .await
        .expect("sweeper::run stopped before the next sweep")
        .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
}

#[test]
fn us3_03_each_interval_sweeps_expired_keys() {
    let _one = one_sweep_test();
    let db = run(shared_db());
    let ids = Arc::new(ids(SCHEDULE_SEED, SCHEDULE_OFFSET));
    paused_runtime().block_on(async {
        let (db_, ids_) = (db.clone(), ids.clone());
        let kept = on_shared(async move { key_of_age(&db_, &ids_, TTL).await }).await;
        let mut expired = seed_expired(&db, &ids).await;
        let (sender, mut done) = mpsc::unbounded_channel();
        let start = tokio::time::Instant::now();
        let sweeper = tokio::spawn(sweeper::run(
            INTERVAL,
            sweep_job(db.clone(), ids.clock.clone(), sender),
        ));
        for sweep in 0..SWEEPS {
            if sweep > 0 {
                // The sweeper waits for its next tick; nothing sweeps before `advance`.
                expired = seed_expired(&db, &ids).await;
                tokio::time::advance(INTERVAL).await;
            }
            let ended = next_sweep(&mut done).await;
            assert_eq!(
                ended - start,
                INTERVAL * sweep,
                "sweep {sweep} off schedule"
            );
            let (db_, swept) = (db.clone(), expired.clone());
            let (expired_left, kept_left) = on_shared(async move {
                (
                    count_idempotency_keys(&db_, &swept).await,
                    count_idempotency_keys(&db_, &[kept]).await,
                )
            })
            .await;
            assert_eq!(expired_left, 0, "sweep {sweep} left expired keys");
            assert_eq!(
                kept_left, ONE_KEY,
                "sweep {sweep} deleted a key within retention"
            );
        }
        sweeper.abort();
    });
}

#[test]
fn us3_04_a_hung_sweep_fails_by_its_bound() {
    let _one = one_sweep_test();
    let db = run(shared_db());
    let ids = Arc::new(ids(BOUND_SEED, BOUND_OFFSET));
    paused_runtime().block_on(async {
        let expired = seed_expired(&db, &ids).await;
        let (sender, mut done) = mpsc::unbounded_channel();
        let sweeper = tokio::spawn(sweeper::run(
            INTERVAL,
            sweep_job(db.clone(), ids.clock.clone(), sender),
        ));
        next_sweep(&mut done).await;
        sweeper.abort();
        let db_ = db.clone();
        let left = on_shared(async move { count_idempotency_keys(&db_, &expired).await }).await;
        assert_eq!(left, 0);
    });
}
