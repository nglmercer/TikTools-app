//! Focused native client implementation; shared public contracts remain at the crate root.
pub(super) mod bundle;
pub(super) mod bundle_validation;
pub(super) mod config;
pub(super) mod connection;
pub(super) mod control;
pub(super) mod errors;
pub(super) mod initialize;
pub(super) mod metadata;
pub(super) mod pump;
pub(super) mod queries;
pub(super) mod session;
pub(super) mod socket;
