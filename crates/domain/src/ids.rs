//! Identifiers. List IDs act as access secrets (FR-022, research R1): they are UUIDv4 from the
//! OS random source, generated outside the domain through [`crate::ports::ListIdGenerator`].
//! Task IDs are UUIDv7 (constitution default).

use std::fmt;

use uuid::Uuid;

use crate::errors::{InvalidId, InvalidIdempotencyKey};

/// ID of a task list (UUIDv4; the list's address).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ListId(Uuid);

/// ID of a task (UUIDv7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TaskId(Uuid);

/// Client-chosen key that makes a write request idempotent (FR-015, research R3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct IdempotencyKey(Uuid);

macro_rules! uuid_newtype {
    ($name:ident, $error:ty, $err_value:expr) => {
        impl $name {
            /// Wraps a UUID.
            #[must_use]
            pub const fn from_uuid(value: Uuid) -> Self {
                Self(value)
            }

            /// Parses the hyphenated UUID form.
            ///
            /// # Errors
            ///
            /// Returns an error if `text` is not a hyphenated UUID.
            pub fn parse(text: &str) -> Result<Self, $error> {
                if text.len() != uuid::fmt::Hyphenated::LENGTH {
                    return Err($err_value);
                }
                Uuid::try_parse(text).map(Self).map_err(|_| $err_value)
            }

            /// The wrapped UUID.
            #[must_use]
            pub const fn as_uuid(&self) -> Uuid {
                self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                fmt::Display::fmt(&self.0.hyphenated(), f)
            }
        }
    };
}

uuid_newtype!(ListId, InvalidId, InvalidId);
uuid_newtype!(TaskId, InvalidId, InvalidId);
uuid_newtype!(IdempotencyKey, InvalidIdempotencyKey, InvalidIdempotencyKey);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_accepts_only_the_hyphenated_form() {
        let text = Uuid::nil().hyphenated().to_string();
        assert!(ListId::parse(&text).is_ok());
        assert_eq!(
            ListId::parse(&Uuid::nil().simple().to_string()),
            Err(InvalidId)
        );
        assert_eq!(TaskId::parse("not-a-uuid"), Err(InvalidId));
        assert_eq!(IdempotencyKey::parse(""), Err(InvalidIdempotencyKey));
    }

    #[test]
    fn display_round_trips() {
        let text = Uuid::max().hyphenated().to_string();
        let id = ListId::parse(&text).unwrap();
        assert_eq!(id.to_string(), text);
    }
}
