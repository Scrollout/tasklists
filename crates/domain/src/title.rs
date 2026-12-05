//! List and task titles (FR-002 to FR-008, research R6).
//!
//! A title is trimmed with Unicode whitespace rules, then counted in extended grapheme
//! clusters: characters as the user sees them ("é" → 1, "👍" → 1).

use thiserror::Error;
use unicode_segmentation::UnicodeSegmentation;

/// Why a title was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum TitleError {
    /// Empty after trimming (FR-003, FR-006).
    #[error("title is required")]
    Required,
    /// More than `max` grapheme clusters after trimming (FR-004, FR-007).
    #[error("title is longer than {max} characters")]
    TooLong {
        /// The grapheme limit that was exceeded.
        max: usize,
    },
    /// Contains U+0000, which storage cannot hold (found by contract fuzzing).
    #[error("title contains an invalid character")]
    InvalidCharacter,
}

/// Trims `raw` and checks it holds `1..=max` grapheme clusters and no U+0000.
fn parse_title(raw: &str, max: usize) -> Result<String, TitleError> {
    if raw.contains('\0') {
        return Err(TitleError::InvalidCharacter);
    }
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(TitleError::Required);
    }
    // Stop counting one past the limit: bounded work for any input size.
    if trimmed.graphemes(true).take(max + 1).count() > max {
        return Err(TitleError::TooLong { max });
    }
    Ok(trimmed.to_owned())
}

/// Title of a task list: trimmed, 1 to [`ListTitle::MAX_GRAPHEMES`] grapheme clusters.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ListTitle(String);

impl ListTitle {
    /// Most grapheme clusters in a list title (FR-004). Mirrored in OpenAPI `x-max-graphemes`.
    pub const MAX_GRAPHEMES: usize = 100;

    /// Trims and checks `raw`.
    ///
    /// # Errors
    ///
    /// [`TitleError::Required`] if blank, [`TitleError::TooLong`] if over the limit,
    /// [`TitleError::InvalidCharacter`] if it contains U+0000.
    pub fn parse(raw: &str) -> Result<Self, TitleError> {
        parse_title(raw, Self::MAX_GRAPHEMES).map(Self)
    }

    /// The trimmed title.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Title of a task: trimmed, 1 to [`TaskTitle::MAX_GRAPHEMES`] grapheme clusters; repeats
/// allowed (FR-008).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TaskTitle(String);

impl TaskTitle {
    /// Most grapheme clusters in a task title (FR-007). Mirrored in OpenAPI `x-max-graphemes`.
    pub const MAX_GRAPHEMES: usize = 200;

    /// Trims and checks `raw`.
    ///
    /// # Errors
    ///
    /// [`TitleError::Required`] if blank, [`TitleError::TooLong`] if over the limit,
    /// [`TitleError::InvalidCharacter`] if it contains U+0000.
    pub fn parse(raw: &str) -> Result<Self, TitleError> {
        parse_title(raw, Self::MAX_GRAPHEMES).map(Self)
    }

    /// The trimmed title.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
