//! # IC Canister Core Library
//!
//! Common features and utilities for IC canisters that are built on top of the CDK and expose reusable features.
//!
//! Some of the features include:
//!
//! - Ramdon number generation.
//! - UUID generation.

#![expect(deprecated, reason = "ic-cdk 0.18 deprecates APIs used here")]

pub mod api;
pub mod backup_snapshots;
pub mod cdk;
pub mod cmc;
pub mod deserialize;
pub mod http;
pub mod install_chunked_code;
pub mod metrics;
pub mod model;
pub mod repository;
pub mod timers;

pub mod pagination;
pub mod types;
pub mod utils;

pub use orbit_essentials_macros::*;
