//! Host-side OBS widget operations: status probing and clipboard copy.
//!
//! The WebView must never see raw gateway secrets: plugin settings arrive
//! redacted (`••••••••`), so the Widgets tab cannot build OBS URLs itself.
//! These operations run entirely on the host. Copied OBS URLs carry no
//! credential at all — only the document id — because pages served by the
//! gateway authenticate by same-origin at the WebSocket handshake and the
//! gateway scopes topics to the document's behavior. Tokens never appear
//! in logs, errors, or RPC results.

mod documents;
mod probe;
mod settings;
mod status;

pub use documents::{WidgetDocument, WidgetDocumentSaveResult, WidgetDocumentSummary};
#[cfg(test)]
use probe::parse_http_status;
use probe::probe_gateway;

use super::OperationError;
use crate::services::SECRET_SETTING_PLACEHOLDER;
use serde::Deserialize;
use serde::Serialize;

pub const GATEWAY_PLUGIN_ID: &str = "tiktools.event-gateway";
pub const GATEWAY_DEFAULT_PORT: u16 = 17_452;

const PROBE_WIDGETS: &[&str] = &[
    "follow",
    "gift",
    "chat",
    "share",
    "subscribe",
    "likes",
    "ranking",
    "cloud-overlay",
];

/// Loopback probe budget per connection phase. The gateway answers from
/// memory on loopback, so anything slower means it is not there.
const PROBE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(2);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum WidgetsState {
    /// The Event Gateway plugin is not installed/discovered.
    Missing,
    /// Installed but disabled (or unavailable).
    Disabled,
    /// Enabled but its process is not running.
    Stopped,
    /// Process running, loopback port not accepting yet (mid-startup).
    Starting,
    /// Running (or ready to run) but no usable widget credential is stored.
    CredentialUnavailable,
    /// Gateway answers but `/widgets/*` is not served (assets missing).
    AssetsMissing,
    /// Reachable socket but no valid gateway HTTP answers.
    Unreachable,
    /// Credential present, health OK, every widget bundle served.
    Ready,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct WidgetsStatusResult {
    pub state: WidgetsState,
    pub port: u16,
    /// Human-safe detail; never contains secrets.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct WidgetsCopyResult {
    pub ok: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ProbeOutcome {
    /// Nothing listening (yet): refused, timed out, or DNS-less failure.
    NotListening,
    /// Connected, but no valid gateway HTTP answer.
    BadGateway,
    /// Health OK, but at least one widget bundle 404s.
    AssetsMissing,
    /// Health OK and both widget bundles served.
    Ready,
}

const GATEWAY_LOOPBACK_V4: &str = "127.0.0.1";

#[cfg(test)]
mod tests;
