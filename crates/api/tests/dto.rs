//! Response encoding: a body that cannot be serialized is a bug, never an empty stored body.

use api::dto::to_json;
use serde::ser::{Error, Serialize, Serializer};

/// A value whose serialization always fails.
struct Unserializable;

impl Serialize for Unserializable {
    fn serialize<S: Serializer>(&self, _: S) -> Result<S::Ok, S::Error> {
        Err(S::Error::custom("cannot serialize"))
    }
}

#[test]
#[should_panic(expected = "response DTOs serialize")]
fn serialization_failure_is_not_an_empty_body() {
    let _ = to_json(&Unserializable);
}
