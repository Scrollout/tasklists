//! Expiry sweep for idempotency keys (research R3): every
//! `IDEMPOTENCY_SWEEP_INTERVAL_SECONDS`, delete keys created before `now − TTL`, in batches.
//! The cutoff comes from the injected clock and is passed as a parameter (no `now()` in SQL).

use std::sync::Arc;

use domain::ports::Clock;
use domain::{StorageUnavailable, Timestamp};
use time::Duration;

use crate::Database;

/// Sweeper settings (from `Config`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SweepSettings {
    /// Key retention (`IDEMPOTENCY_TTL_HOURS`).
    pub ttl: Duration,
    /// Time between sweeps (`IDEMPOTENCY_SWEEP_INTERVAL_SECONDS`).
    pub interval: std::time::Duration,
    /// Most rows deleted per statement (`IDEMPOTENCY_SWEEP_BATCH_SIZE`).
    pub batch_size: u32,
}

/// Deletes at most `batch_size` keys created before `cutoff`; returns how many.
///
/// # Errors
///
/// [`StorageUnavailable`] if the database fails.
pub async fn sweep_batch(
    db: &Database,
    cutoff: Timestamp,
    batch_size: u32,
) -> Result<u64, StorageUnavailable> {
    sqlx::query_file!(
        "queries/delete_expired_idempotency_keys.sql",
        cutoff.as_offset_date_time(),
        i64::from(batch_size),
    )
    .execute(db.pool())
    .await
    .map(|result| result.rows_affected())
    .map_err(|error| {
        tracing::error!(%error, "idempotency sweep batch failed");
        StorageUnavailable
    })
}

/// Deletes every key created before `clock.now() − ttl`, one batch at a time; returns how many.
///
/// # Errors
///
/// [`StorageUnavailable`] if the database fails.
pub async fn sweep_expired(
    db: &Database,
    clock: &dyn Clock,
    ttl: Duration,
    batch_size: u32,
) -> Result<u64, StorageUnavailable> {
    let Some(cutoff) = clock.now().checked_sub(ttl) else {
        return Ok(0);
    };
    let mut total = 0;
    loop {
        let deleted = sweep_batch(db, cutoff, batch_size).await?;
        total += deleted;
        if deleted < u64::from(batch_size) {
            return Ok(total);
        }
    }
}

/// Runs [`sweep_expired`] every `settings.interval`, forever. Failures are retried next time.
pub async fn run(db: Database, clock: Arc<dyn Clock>, settings: SweepSettings) {
    let mut ticks = tokio::time::interval(settings.interval);
    ticks.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        ticks.tick().await;
        // A failed sweep leaves keys for the next tick; nothing else depends on it.
        // `sweep_batch` already logged the cause.
        let _ = sweep_expired(&db, clock.as_ref(), settings.ttl, settings.batch_size).await;
    }
}
