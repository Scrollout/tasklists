//! HTTP adapter and composition root for Tasklists (constitution Principle IV): maps requests
//! to feature commands and feature results to responses. No business rules live here.
#![forbid(unsafe_code)]
// Loop invariants are attributes on statements, which only the Verus run needs (005 research R3).
#![cfg_attr(verus_only, feature(stmt_expr_attributes, proc_macro_hygiene))]

// Proof code (constitution XI): `verus_only` is set by `cargo verus` alone, so builds never see it.
#[cfg(verus_only)]
use vstd::prelude::*;

pub mod app;
pub mod config;
pub mod dto;
pub mod extract;
pub mod problem;
pub mod problem_types;
pub mod rate_limit;
pub mod routes;
pub mod server;
pub mod static_files;
pub mod system;
pub mod telemetry;
