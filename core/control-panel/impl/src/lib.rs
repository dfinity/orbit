//! # Control panel canister
//!
//! The control panel canister is responsible for providing helper functions for Orbit deployments
//! and managing user subscriptions.

#![expect(deprecated, reason = "ic-cdk 0.18 deprecates APIs used here")]

pub const SERVICE_NAME: &str = "control_panel";
pub const SYSTEM_VERSION: &str = env!("CARGO_PKG_VERSION");

pub mod controllers;
pub mod core;
pub mod errors;
pub mod mappers;
pub mod models;
pub mod repositories;
pub mod services;
