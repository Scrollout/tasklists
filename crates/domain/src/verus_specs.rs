//! Spec-side statements for the Verus proofs (constitution XI). Compiled only under
//! `cfg(verus_only)`, which `cargo verus` sets; builds never see this module.
//!
//! Spec constants live here once (constitution IX, research R5). The product constants
//! (`TaskList::MAX_TASKS`, `Version::MAX`) stay the one runtime source; a proof fails if the two
//! drift apart.

use vstd::prelude::*;

verus! {

/// Most tasks in one list.
// 001 FR-023
pub open spec const SPEC_MAX_TASKS: int = 100;

/// Largest version: the largest value storage holds (`i32::MAX`).
// 001 T157
pub open spec const SPEC_MAX_VERSION: int = 2_147_483_647;

} // verus!

// Type specs: the proofs about `Task` need its field types to exist for Verus. All are opaque
// (no assumed behavior): a proof can compare two values (spec equality) and nothing else.
// Specs over third-party crates (`uuid`, `time`, `unicode-segmentation`): `TaskId`, `ListId`
// (wrap `uuid::Uuid`), `Timestamp` (wraps `time::OffsetDateTime`), `TaskTitle` (wraps `String`
// from `unicode-segmentation`-checked text). None assumes a behavior of those crates.
verus! {

#[verifier::external_type_specification]
#[verifier::external_body]
pub struct ExTaskId(crate::ids::TaskId);

#[verifier::external_type_specification]
#[verifier::external_body]
pub struct ExListId(crate::ids::ListId);

#[verifier::external_type_specification]
#[verifier::external_body]
pub struct ExTimestamp(crate::time::Timestamp);

#[verifier::external_type_specification]
#[verifier::external_body]
pub struct ExTaskTitle(crate::title::TaskTitle);

#[verifier::external_type_specification]
#[verifier::external_body]
pub struct ExListTitle(crate::title::ListTitle);

#[verifier::external_type_specification]
#[verifier::external_body]
pub struct ExInvalidStoredData(crate::errors::InvalidStoredData);

// Trusted (TL-11): the derived `PartialEq` of `ListId` agrees with spec equality.
pub assume_specification[ <crate::ids::ListId as PartialEq>::eq ](
    a: &crate::ids::ListId,
    b: &crate::ids::ListId,
) -> (r: bool)
    ensures
        r == (*a == *b),
;

} // verus!
