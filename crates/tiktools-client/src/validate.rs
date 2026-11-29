//! Params validation for dry-run and agent flows.
//!
//! Delegates to the control router's own per-method validators, so the
//! registry that serves requests is the only list of methods and params
//! types: a new RPC is validated the moment it is registered.

use super::ClientError;
use std::sync::OnceLock;
use tiktools_control_api::{ControlApi, ControlRouter};

fn router() -> &'static ControlRouter {
    static ROUTER: OnceLock<ControlRouter> = OnceLock::new();
    ROUTER.get_or_init(|| {
        let mut router = ControlRouter::new();
        ControlApi::register_all(&mut router);
        router
    })
}

/// Validates `params` for `method` without executing it.
/// Unknown methods fail with `method_not_found`; shape mismatches
/// fail with `invalid_params`, exactly like the host.
pub fn validate_params(method: &str, params: &serde_json::Value) -> Result<(), ClientError> {
    router()
        .validate_params(method, params)
        .map_err(|error| ClientError::new(error.code, error.message))
}
