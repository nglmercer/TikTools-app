//! Automation action runtime: dispatch, execution, and action transports.
//!
//! The engine stays a set of `AppCore` impl blocks grouped by transport so
//! each file owns one responsibility: [`dispatch`](self) holds the test
//! harnesses and live event fan-out, [`execution`](self) the timeout wrapper
//! plus run recording and core action-type dispatch, [`media_actions`](self)
//! local audio playback, [`http_actions`](self) HTTP actions with the
//! hardened sender shared by declarative plugin fetches, and
//! [`samples`](self) the per-type sample events the test harness falls
//! back to when no live event of that type has been seen yet.

pub(crate) mod action_input;
mod approved_effects;
mod approved_flow;
#[cfg_attr(not(feature = "http"), allow(dead_code))]
pub(crate) mod body_transforms;
pub(crate) mod context;
mod dispatch;
mod execution;
#[cfg(feature = "persistence")]
mod external_effects;
mod http_actions;
mod media_actions;
pub(crate) mod samples;
#[cfg(test)]
mod tests;

pub(crate) use http_actions::HardenedHttpRequest;
