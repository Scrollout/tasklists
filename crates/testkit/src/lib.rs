//! Test support for every layer: builders, `proptest` generators, a fixed clock, and
//! repeatable ID generators (constitution Principles III and IX).
//!
//! Use only from `tests/` directories (integration tests), so types match across the
//! dev-dependency cycle with `domain`. Not a layer: never a normal dependency.
#![forbid(unsafe_code)]
// A failed builder fails only the test that used it.
#![allow(clippy::expect_used, clippy::missing_panics_doc)]

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

use domain::ports::{
    Clock, ListIdGenerator, RequestFingerprint, ResponseEncoder, StoredResponse, TaskIdGenerator,
};
use domain::{
    IdempotencyKey, ListId, ListTitle, Position, Task, TaskId, TaskList, TaskStatus, TaskTitle,
    Timestamp, Version,
};
use proptest::prelude::*;
use time::{Duration, OffsetDateTime};
use uuid::Builder;

// ---------------------------------------------------------------------------------------------
// Time
// ---------------------------------------------------------------------------------------------

/// Seconds since the Unix epoch of the default test instant (2026-01-01T00:00:00Z).
const DEFAULT_INSTANT_UNIX_SECONDS: i64 = 1_767_225_600;

/// The default test instant. Tests never read the system clock.
#[must_use]
pub fn an_instant() -> Timestamp {
    Timestamp::from_offset_date_time(
        OffsetDateTime::from_unix_timestamp(DEFAULT_INSTANT_UNIX_SECONDS)
            .expect("the default instant is in range"),
    )
}

/// A clock that only moves when told to.
#[derive(Debug)]
pub struct FixedClock {
    now: Mutex<Timestamp>,
}

impl FixedClock {
    /// A clock stopped at `start`.
    #[must_use]
    pub fn at(start: Timestamp) -> Self {
        Self {
            now: Mutex::new(start),
        }
    }

    /// A clock stopped at [`an_instant`].
    #[must_use]
    pub fn new() -> Self {
        Self::at(an_instant())
    }

    /// Moves the clock to `instant`.
    pub fn set(&self, instant: Timestamp) {
        *self.now.lock().unwrap_or_else(PoisonError::into_inner) = instant;
    }

    /// Moves the clock forward (or back, for a negative duration).
    pub fn advance(&self, by: Duration) {
        let mut now = self.now.lock().unwrap_or_else(PoisonError::into_inner);
        *now = now.checked_add(by).expect("test clock stays in range");
    }
}

impl Default for FixedClock {
    fn default() -> Self {
        Self::new()
    }
}

impl Clock for FixedClock {
    fn now(&self) -> Timestamp {
        *self.now.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

// ---------------------------------------------------------------------------------------------
// IDs
// ---------------------------------------------------------------------------------------------

/// Repeatable ID generator: the same seed always yields the same IDs.
///
/// List IDs are UUIDv4 built from seeded bytes; task IDs are UUIDv7 built from the
/// [`FixedClock`] time and a counter.
#[derive(Debug)]
pub struct SequentialIds {
    seed: u64,
    counter: AtomicU64,
    clock: Arc<FixedClock>,
}

impl SequentialIds {
    /// A generator seeded with `seed`, reading task-ID time from `clock`.
    #[must_use]
    pub fn new(seed: u64, clock: Arc<FixedClock>) -> Self {
        Self {
            seed,
            counter: AtomicU64::new(0),
            clock,
        }
    }

    /// A generator with seed 0 and its own [`FixedClock`] at [`an_instant`].
    #[must_use]
    pub fn with_default_seed() -> Self {
        Self::new(0, Arc::new(FixedClock::new()))
    }

    fn next_bytes(&self) -> [u8; 16] {
        let n = self.counter.fetch_add(1, Ordering::Relaxed);
        let high = splitmix64(self.seed ^ splitmix64(n));
        let low = splitmix64(high ^ n);
        let mut bytes = [0_u8; 16];
        bytes[..8].copy_from_slice(&high.to_le_bytes());
        bytes[8..].copy_from_slice(&low.to_le_bytes());
        bytes
    }
}

impl ListIdGenerator for SequentialIds {
    fn next_list_id(&self) -> ListId {
        ListId::from_uuid(Builder::from_random_bytes(self.next_bytes()).into_uuid())
    }
}

impl TaskIdGenerator for SequentialIds {
    fn next_task_id(&self) -> TaskId {
        let millis = u64::try_from(self.clock.now().unix_timestamp_millis())
            .expect("test instants are after the Unix epoch");
        let bytes = self.next_bytes();
        let mut random = [0_u8; 10];
        random.copy_from_slice(&bytes[..10]);
        TaskId::from_uuid(Builder::from_unix_timestamp_millis(millis, &random).into_uuid())
    }
}

impl SequentialIds {
    /// A new idempotency key (UUIDv4 from seeded bytes).
    #[must_use]
    pub fn next_key(&self) -> IdempotencyKey {
        IdempotencyKey::from_uuid(Builder::from_random_bytes(self.next_bytes()).into_uuid())
    }
}

/// `SplitMix64` step: a small, well-mixed, deterministic bit mixer.
const fn splitmix64(state: u64) -> u64 {
    let mut z = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Process-wide generator used by `build()`: IDs differ across builds and repeat across runs.
fn shared_ids() -> &'static SequentialIds {
    static SHARED: LazyLock<SequentialIds> = LazyLock::new(SequentialIds::with_default_seed);
    &SHARED
}

// ---------------------------------------------------------------------------------------------
// Titles
// ---------------------------------------------------------------------------------------------

static TITLE_COUNTER: AtomicU64 = AtomicU64::new(1);

fn next_title_number() -> u64 {
    TITLE_COUNTER.fetch_add(1, Ordering::Relaxed)
}

/// Text of a valid, unique list title.
#[must_use]
pub fn list_title_text() -> String {
    format!("List {}", next_title_number())
}

/// Text of a valid, unique task title.
#[must_use]
pub fn task_title_text() -> String {
    format!("Task {}", next_title_number())
}

/// A valid, unique list title.
#[must_use]
pub fn a_list_title() -> ListTitle {
    ListTitle::parse(&list_title_text()).expect("builder title is valid")
}

/// A valid, unique task title.
#[must_use]
pub fn a_task_title() -> TaskTitle {
    TaskTitle::parse(&task_title_text()).expect("builder title is valid")
}

/// Graphemes that stay separate when concatenated, each counted as one character (FR-002).
pub const GRAPHEME_EDGE_CASES: &[&str] = &[
    "\u{e9}",                                      // é, precomposed
    "e\u{301}",                                    // é, e + combining acute accent
    "\u{1F44D}",                                   // 👍
    "\u{1F44D}\u{1F3FD}",                          // 👍 with skin tone modifier
    "\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}", // 👨‍👩‍👧, ZWJ sequence
    "\u{1F1F7}\u{1F1F4}",                          // 🇷🇴, regional indicator pair
    "\u{5B57}",                                    // 字
];

/// Text made of exactly `graphemes` user-visible characters, mixing ASCII, accents, and emoji.
#[must_use]
pub fn title_of_graphemes(graphemes: usize) -> String {
    (0..graphemes)
        .map(|i| {
            if i % 2 == 0 {
                "a"
            } else {
                GRAPHEME_EDGE_CASES[(i / 2) % GRAPHEME_EDGE_CASES.len()]
            }
        })
        .collect()
}

// ---------------------------------------------------------------------------------------------
// proptest strategies
// ---------------------------------------------------------------------------------------------

/// Whitespace removed by `str::trim` (Unicode `White_Space`).
const WHITESPACE: &[&str] = &[" ", "\t", "\n", "\u{a0}", "\u{2003}", "\u{3000}"];

/// Most padding added around a generated title.
const MAX_PADDING: usize = 3;

/// Longest blank title generated.
const MAX_BLANK_LEN: usize = 8;

/// Most extra graphemes beyond a limit in [`too_long_title`].
const MAX_EXCESS: usize = 20;

fn visible_grapheme() -> impl Strategy<Value = &'static str> {
    prop_oneof![
        proptest::sample::select(&["a", "Z", "7", "-", "!"][..]),
        proptest::sample::select(GRAPHEME_EDGE_CASES),
    ]
}

fn inner_grapheme() -> impl Strategy<Value = &'static str> {
    prop_oneof![4 => visible_grapheme(), 1 => Just(" ")]
}

fn padding() -> impl Strategy<Value = String> {
    proptest::collection::vec(proptest::sample::select(WHITESPACE), 0..=MAX_PADDING)
        .prop_map(|parts| parts.concat())
}

/// `(raw text, trimmed text, grapheme count)` for a title with `min..=max` graphemes after
/// trimming, possibly padded with whitespace.
fn title_with_graphemes(min: usize, max: usize) -> impl Strategy<Value = (String, String, usize)> {
    (min..=max)
        .prop_flat_map(|len| {
            let inner_len = len.saturating_sub(2);
            (
                visible_grapheme(),
                proptest::collection::vec(inner_grapheme(), inner_len),
                visible_grapheme(),
                padding(),
                padding(),
                Just(len),
            )
        })
        .prop_map(|(first, inner, last, before, after, len)| {
            let trimmed = match len {
                1 => first.to_owned(),
                _ => format!("{first}{}{last}", inner.concat()),
            };
            (format!("{before}{trimmed}{after}"), trimmed, len)
        })
}

/// Raw text of a valid list title (may carry leading and trailing whitespace).
pub fn valid_list_title() -> impl Strategy<Value = String> {
    title_with_graphemes(1, ListTitle::MAX_GRAPHEMES).prop_map(|(raw, _, _)| raw)
}

/// Raw text of a valid task title (may carry leading and trailing whitespace).
pub fn valid_task_title() -> impl Strategy<Value = String> {
    title_with_graphemes(1, TaskTitle::MAX_GRAPHEMES).prop_map(|(raw, _, _)| raw)
}

/// `(raw, trimmed, grapheme count)` for titles of `1..=max` graphemes.
pub fn title_parts(max: usize) -> impl Strategy<Value = (String, String, usize)> {
    title_with_graphemes(1, max)
}

/// Raw text with more than `max` graphemes after trimming.
pub fn too_long_title(max: usize) -> impl Strategy<Value = String> {
    title_with_graphemes(max + 1, max + MAX_EXCESS).prop_map(|(raw, _, _)| raw)
}

/// Empty or whitespace-only text.
pub fn blank_title() -> impl Strategy<Value = String> {
    proptest::collection::vec(proptest::sample::select(WHITESPACE), 0..=MAX_BLANK_LEN)
        .prop_map(|parts| parts.concat())
}

/// One grapheme cluster that a user sees as one character.
pub fn grapheme_edge_cases() -> impl Strategy<Value = &'static str> {
    proptest::sample::select(GRAPHEME_EDGE_CASES)
}

// ---------------------------------------------------------------------------------------------
// Entity builders
// ---------------------------------------------------------------------------------------------

/// Builder for a [`TaskList`].
#[derive(Debug, Clone)]
pub struct ListBuilder {
    id: Option<ListId>,
    title: Option<ListTitle>,
    created_at: Timestamp,
    task_count: usize,
}

/// A list with a unique title, a seeded ID, no tasks, created at [`an_instant`].
#[must_use]
pub fn a_list() -> ListBuilder {
    ListBuilder {
        id: None,
        title: None,
        created_at: an_instant(),
        task_count: 0,
    }
}

impl ListBuilder {
    #[must_use]
    pub fn with_id(mut self, id: ListId) -> Self {
        self.id = Some(id);
        self
    }

    #[must_use]
    pub fn with_title(mut self, title: ListTitle) -> Self {
        self.title = Some(title);
        self
    }

    #[must_use]
    pub fn with_created_at(mut self, at: Timestamp) -> Self {
        self.created_at = at;
        self
    }

    /// Adds `count` tasks with unique titles (at most [`TaskList::MAX_TASKS`]).
    #[must_use]
    pub fn with_tasks(mut self, count: usize) -> Self {
        self.task_count = count;
        self
    }

    /// Builds the list, generating missing IDs from `ids`.
    pub fn build_with(self, ids: &SequentialIds) -> TaskList {
        let id = self.id.unwrap_or_else(|| ids.next_list_id());
        let title = self.title.unwrap_or_else(a_list_title);
        let mut list = TaskList::create(id, title, self.created_at);
        for _ in 0..self.task_count {
            list.add_task(ids.next_task_id(), a_task_title(), self.created_at)
                .expect("builder task count is within the limit");
        }
        list
    }

    /// Builds the list with the process-wide seeded ID generator.
    #[must_use]
    pub fn build(self) -> TaskList {
        self.build_with(shared_ids())
    }
}

/// Builder for a standalone [`Task`].
#[derive(Debug, Clone)]
pub struct TaskBuilder {
    id: Option<TaskId>,
    list_id: Option<ListId>,
    title: Option<TaskTitle>,
    position: usize,
    status: TaskStatus,
    version: u32,
    at: Timestamp,
}

/// An open task at position 1, version 1, created at [`an_instant`].
#[must_use]
pub fn a_task() -> TaskBuilder {
    TaskBuilder {
        id: None,
        list_id: None,
        title: None,
        position: 1,
        status: TaskStatus::Open,
        version: 1,
        at: an_instant(),
    }
}

impl TaskBuilder {
    #[must_use]
    pub fn with_id(mut self, id: TaskId) -> Self {
        self.id = Some(id);
        self
    }

    #[must_use]
    pub fn with_list_id(mut self, list_id: ListId) -> Self {
        self.list_id = Some(list_id);
        self
    }

    #[must_use]
    pub fn with_title(mut self, title: TaskTitle) -> Self {
        self.title = Some(title);
        self
    }

    #[must_use]
    pub fn with_position(mut self, position: usize) -> Self {
        self.position = position;
        self
    }

    #[must_use]
    pub fn with_status(mut self, status: TaskStatus) -> Self {
        self.status = status;
        self
    }

    #[must_use]
    pub fn with_version(mut self, version: u32) -> Self {
        self.version = version;
        self
    }

    #[must_use]
    pub fn with_time(mut self, at: Timestamp) -> Self {
        self.at = at;
        self
    }

    /// Builds the task, generating missing IDs from `ids`.
    pub fn build_with(self, ids: &SequentialIds) -> Task {
        Task::from_parts(domain::task::TaskParts {
            id: self.id.unwrap_or_else(|| ids.next_task_id()),
            list_id: self.list_id.unwrap_or_else(|| ids.next_list_id()),
            title: self.title.unwrap_or_else(a_task_title),
            position: Position::new(self.position).expect("builder position is valid"),
            status: self.status,
            version: Version::new(self.version).expect("builder version is valid"),
            created_at: self.at,
            updated_at: self.at,
        })
    }

    /// Builds the task with the process-wide seeded ID generator.
    #[must_use]
    pub fn build(self) -> Task {
        self.build_with(shared_ids())
    }
}

// ---------------------------------------------------------------------------------------------
// Write requests
// ---------------------------------------------------------------------------------------------

static FINGERPRINT_COUNTER: AtomicU64 = AtomicU64::new(1);

/// A unique request fingerprint (distinct path and body per call).
#[must_use]
pub fn a_fingerprint() -> RequestFingerprint {
    let n = FINGERPRINT_COUNTER.fetch_add(1, Ordering::Relaxed);
    RequestFingerprint {
        method: "POST".to_owned(),
        path: format!("/test/{n}"),
        body: format!("{{\"n\":{n}}}").into_bytes(),
    }
}

/// Status stored by [`DebugEncoder`]: "created".
pub const ENCODED_STATUS: u16 = 201;

/// Encodes any value as its `Debug` text, so tests can compare stored responses.
#[derive(Debug, Clone, Copy, Default)]
pub struct DebugEncoder;

impl<T: std::fmt::Debug> ResponseEncoder<T> for DebugEncoder {
    fn encode(&self, value: &T) -> StoredResponse {
        StoredResponse {
            status: ENCODED_STATUS,
            body: format!("{value:?}"),
        }
    }
}
