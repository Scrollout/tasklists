//! Standard-library facts the Verus proofs trust without proof (trial list TL-8).
//!
//! Empty unless the `verus` feature is on (`cargo verus focus -F verus`), so normal builds do
//! not compile `vstd`.
#![forbid(unsafe_code)]
#![cfg(feature = "verus")]

use std::num::NonZeroU32;

use vstd::prelude::*;

verus! {

/// `NonZeroU32::saturating_add`: the sum, capped at `u32::MAX`.
pub assume_specification[ NonZeroU32::saturating_add ](a: NonZeroU32, b: u32) -> (r: NonZeroU32)
    ensures
        r@ == if a@ + b > 0xffff_ffffu32 { 0xffff_ffffu32 } else { (a@ + b) as u32 },
;

} // verus!
