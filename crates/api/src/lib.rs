//! HTTP adapter and composition root for Tasklists (constitution Principle IV): maps requests
//! to feature commands and feature results to responses. No business rules live here.
#![forbid(unsafe_code)]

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
