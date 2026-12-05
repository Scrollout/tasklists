//! Points in time, always UTC (constitution: store UTC, render in the user's locale).

use time::{Duration, OffsetDateTime, UtcOffset};

/// A UTC point in time. Produced by an injected [`crate::ports::Clock`], never read from the
/// system inside the domain.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Timestamp(OffsetDateTime);

impl Timestamp {
    /// Converts any offset date-time to UTC.
    #[must_use]
    pub fn from_offset_date_time(value: OffsetDateTime) -> Self {
        Self(value.to_offset(UtcOffset::UTC))
    }

    /// The UTC date-time.
    #[must_use]
    pub const fn as_offset_date_time(&self) -> OffsetDateTime {
        self.0
    }

    /// Milliseconds since the Unix epoch (used for UUIDv7 generation).
    #[must_use]
    pub fn unix_timestamp_millis(&self) -> i128 {
        self.0.unix_timestamp_nanos() / NANOS_PER_MILLI
    }

    /// `self + duration`, or `None` on overflow.
    #[must_use]
    pub fn checked_add(self, duration: Duration) -> Option<Self> {
        self.0.checked_add(duration).map(Self)
    }

    /// `self - duration`, or `None` on overflow.
    #[must_use]
    pub fn checked_sub(self, duration: Duration) -> Option<Self> {
        self.0.checked_sub(duration).map(Self)
    }

    /// The signed duration from `earlier` to `self`.
    #[must_use]
    pub fn duration_since(self, earlier: Self) -> Duration {
        self.0 - earlier.0
    }
}

const NANOS_PER_MILLI: i128 = 1_000_000;
