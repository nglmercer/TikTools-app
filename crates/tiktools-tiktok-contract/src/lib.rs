//! Transport-independent TikTok LIVE contracts shared by the host and the
//! builtin connector process.
//!
//! This crate intentionally does not depend on the socket, signer, or HTTP
//! transport stack. Hosts can compile the live-event pipeline and the wire
//! contract without linking the heavy connector implementation.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::time::Duration;
use thiserror::Error;

pub mod discovery;
pub mod events;
pub mod loss_tracking;

pub use loss_tracking::{LossTracker, LostGeneration, TrackedReceiveError, TrackedReceiver};

pub const TIKTOK_CONNECTOR_PLUGIN_ID: &str = "tiktools.tiktok";
pub const TIKTOK_CONNECTOR_BINARY_NAME: &str = "tiktools-tiktok-connector";
pub const TIKTOK_CONNECT_ACTION: &str = "tiktools.tiktok.connect";
pub const TIKTOK_DISCONNECT_ACTION: &str = "tiktools.tiktok.disconnect";
pub const TIKTOK_PICK_ACTION: &str = "tiktools.tiktok.pick";
pub const TIKTOK_CHANNELS_ACTION: &str = "tiktools.tiktok.channels";
pub const TIKTOK_CREATOR_ROOM_ACTION: &str = "tiktools.tiktok.creatorRoom";
pub const TIKTOK_DRAIN_EVENTS_ACTION: &str = "tiktools.tiktok.drainEvents";
pub const TIKTOK_STATUS_ACTION: &str = "tiktools.tiktok.status";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectRequest {
    pub unique_id: String,
    pub session_cookie: String,
    #[serde(default)]
    pub room_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveryResult {
    pub room_id: Option<String>,
    pub title: Option<String>,
    pub creator: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectionInfo {
    pub unique_id: String,
    /// Native-only evidence that discovery tied this creator to this room.
    /// Ordinary control-plane JSON cannot supply this authority. The connector
    /// wire uses [`ConnectionInfoWire`], which the host accepts only from the
    /// authenticated builtin connector generation.
    #[serde(skip)]
    pub verified_creator: Option<String>,
    pub room_id: String,
    pub title: String,
    pub nickname: String,
    pub avatar_url: Option<String>,
    pub viewers: u64,
    pub total_users: u64,
    pub gifts: Vec<GiftInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GiftInfo {
    pub id: String,
    pub name: String,
    pub diamond_count: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_url: Option<String>,
    #[serde(skip)]
    pub streakable: bool,
}

/// Full connection information for the trusted connector boundary. Unlike
/// [`ConnectionInfo`], this includes provenance fields the host needs to
/// recreate native-only authority after deserialization.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ConnectionInfoWire {
    pub unique_id: String,
    #[serde(default)]
    pub verified_creator: Option<String>,
    pub room_id: String,
    pub title: String,
    pub nickname: String,
    pub avatar_url: Option<String>,
    pub viewers: u64,
    pub total_users: u64,
    #[serde(default)]
    pub gifts: Vec<GiftInfoWire>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct GiftInfoWire {
    pub id: String,
    pub name: String,
    pub diamond_count: u64,
    #[serde(default)]
    pub icon_url: Option<String>,
    #[serde(default)]
    pub streakable: bool,
}

impl From<ConnectionInfo> for ConnectionInfoWire {
    fn from(info: ConnectionInfo) -> Self {
        Self {
            unique_id: info.unique_id,
            verified_creator: info.verified_creator,
            room_id: info.room_id,
            title: info.title,
            nickname: info.nickname,
            avatar_url: info.avatar_url,
            viewers: info.viewers,
            total_users: info.total_users,
            gifts: info.gifts.into_iter().map(GiftInfoWire::from).collect(),
        }
    }
}

impl From<ConnectionInfoWire> for ConnectionInfo {
    fn from(info: ConnectionInfoWire) -> Self {
        Self {
            unique_id: info.unique_id,
            verified_creator: info.verified_creator,
            room_id: info.room_id,
            title: info.title,
            nickname: info.nickname,
            avatar_url: info.avatar_url,
            viewers: info.viewers,
            total_users: info.total_users,
            gifts: info.gifts.into_iter().map(GiftInfo::from).collect(),
        }
    }
}

impl From<GiftInfo> for GiftInfoWire {
    fn from(gift: GiftInfo) -> Self {
        Self {
            id: gift.id,
            name: gift.name,
            diamond_count: gift.diamond_count,
            icon_url: gift.icon_url,
            streakable: gift.streakable,
        }
    }
}

impl From<GiftInfoWire> for GiftInfo {
    fn from(gift: GiftInfoWire) -> Self {
        Self {
            id: gift.id,
            name: gift.name,
            diamond_count: gift.diamond_count,
            icon_url: gift.icon_url,
            streakable: gift.streakable,
        }
    }
}

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum TikTokError {
    #[error("TikTok creator handle is empty")]
    InvalidCreator,
    #[error("TikTok session is empty and guest bootstrap did not provide an identity")]
    EmptySession,
    #[error("TikTok session expired or is no longer accepted; sign in again")]
    SessionExpired,
    #[error("TikTok requires interactive verification before this session can continue")]
    ChallengeRequired,
    #[error("TikTok creator is not live")]
    CreatorOffline,
    #[error("TikTok creator was not found")]
    CreatorNotFound,
    #[error("TikTok discovery failed: {0}")]
    Discovery(String),
    #[error("TikTok rate limit (HTTP 429); wait before reconnecting")]
    RateLimited { retry_after: Option<Duration> },
    #[error("TikTok temporary transport failure: {0}")]
    RetryableTransport(String),
    #[error("TikTok signing bundle failed: {0}")]
    Bundle(String),
    #[error("TikTok signer failed: {0}")]
    Signer(String),
    #[error("TikTok live transport failed: {0}")]
    Transport(String),
    #[error("TikTok client task failed: {0}")]
    Task(String),
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum TikTokErrorWire {
    InvalidCreator,
    EmptySession,
    SessionExpired,
    ChallengeRequired,
    CreatorOffline,
    CreatorNotFound,
    Discovery {
        message: String,
    },
    RateLimited {
        #[serde(default)]
        retry_after_ms: Option<u64>,
    },
    RetryableTransport {
        message: String,
    },
    Bundle {
        message: String,
    },
    Signer {
        message: String,
    },
    Transport {
        message: String,
    },
    Task {
        message: String,
    },
}

impl From<TikTokError> for TikTokErrorWire {
    fn from(error: TikTokError) -> Self {
        match error {
            TikTokError::InvalidCreator => Self::InvalidCreator,
            TikTokError::EmptySession => Self::EmptySession,
            TikTokError::SessionExpired => Self::SessionExpired,
            TikTokError::ChallengeRequired => Self::ChallengeRequired,
            TikTokError::CreatorOffline => Self::CreatorOffline,
            TikTokError::CreatorNotFound => Self::CreatorNotFound,
            TikTokError::Discovery(message) => Self::Discovery { message },
            TikTokError::RateLimited { retry_after } => Self::RateLimited {
                retry_after_ms: retry_after.map(|duration| duration.as_millis() as u64),
            },
            TikTokError::RetryableTransport(message) => Self::RetryableTransport { message },
            TikTokError::Bundle(message) => Self::Bundle { message },
            TikTokError::Signer(message) => Self::Signer { message },
            TikTokError::Transport(message) => Self::Transport { message },
            TikTokError::Task(message) => Self::Task { message },
        }
    }
}

impl From<TikTokErrorWire> for TikTokError {
    fn from(error: TikTokErrorWire) -> Self {
        match error {
            TikTokErrorWire::InvalidCreator => Self::InvalidCreator,
            TikTokErrorWire::EmptySession => Self::EmptySession,
            TikTokErrorWire::SessionExpired => Self::SessionExpired,
            TikTokErrorWire::ChallengeRequired => Self::ChallengeRequired,
            TikTokErrorWire::CreatorOffline => Self::CreatorOffline,
            TikTokErrorWire::CreatorNotFound => Self::CreatorNotFound,
            TikTokErrorWire::Discovery { message } => Self::Discovery(message),
            TikTokErrorWire::RateLimited { retry_after_ms } => Self::RateLimited {
                retry_after: retry_after_ms.map(Duration::from_millis),
            },
            TikTokErrorWire::RetryableTransport { message } => Self::RetryableTransport(message),
            TikTokErrorWire::Bundle { message } => Self::Bundle(message),
            TikTokErrorWire::Signer { message } => Self::Signer(message),
            TikTokErrorWire::Transport { message } => Self::Transport(message),
            TikTokErrorWire::Task { message } => Self::Task(message),
        }
    }
}

impl Serialize for TikTokError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        TikTokErrorWire::from(self.clone()).serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for TikTokError {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        TikTokErrorWire::deserialize(deserializer).map(Self::from)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ErrorPhase {
    Connect,
    Live,
}

/// Events emitted by the connector. The core consumes this stream and decides
/// what belongs in the UI, points engine, automation, and plugins.
#[derive(Debug, Clone)]
#[allow(clippy::large_enum_variant)]
pub enum ClientEvent {
    Connected(ConnectionInfo),
    Event(events::TikToolsEvent),
    Reconnecting {
        attempt: u64,
        delay_ms: u64,
    },
    Disconnected {
        reason: String,
    },
    Error {
        phase: ErrorPhase,
        message: String,
    },
    /// A bounded transport buffer upstream of the host dropped events. This
    /// is internal transport evidence, not live content; the host pump
    /// accounts for it exactly like a local broadcast lag.
    TransportGap {
        count: u64,
        generations: Option<Vec<LostGeneration>>,
    },
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[allow(clippy::large_enum_variant)]
enum ClientEventWire {
    Connected {
        info: ConnectionInfoWire,
    },
    Event {
        event: events::TikToolsEvent,
    },
    Reconnecting {
        attempt: u64,
        delay_ms: u64,
    },
    Disconnected {
        reason: String,
    },
    Error {
        phase: ErrorPhase,
        message: String,
    },
    TransportGap {
        count: u64,
        generations: Option<Vec<LostGeneration>>,
    },
}

impl From<ClientEvent> for ClientEventWire {
    fn from(event: ClientEvent) -> Self {
        match event {
            ClientEvent::Connected(info) => Self::Connected { info: info.into() },
            ClientEvent::Event(event) => Self::Event { event },
            ClientEvent::Reconnecting { attempt, delay_ms } => {
                Self::Reconnecting { attempt, delay_ms }
            }
            ClientEvent::Disconnected { reason } => Self::Disconnected { reason },
            ClientEvent::Error { phase, message } => Self::Error { phase, message },
            ClientEvent::TransportGap { count, generations } => {
                Self::TransportGap { count, generations }
            }
        }
    }
}

impl From<ClientEventWire> for ClientEvent {
    fn from(event: ClientEventWire) -> Self {
        match event {
            ClientEventWire::Connected { info } => Self::Connected(info.into()),
            ClientEventWire::Event { event } => Self::Event(event),
            ClientEventWire::Reconnecting { attempt, delay_ms } => {
                Self::Reconnecting { attempt, delay_ms }
            }
            ClientEventWire::Disconnected { reason } => Self::Disconnected { reason },
            ClientEventWire::Error { phase, message } => Self::Error { phase, message },
            ClientEventWire::TransportGap { count, generations } => {
                Self::TransportGap { count, generations }
            }
        }
    }
}

impl Serialize for ClientEvent {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        ClientEventWire::from(self.clone()).serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for ClientEvent {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        ClientEventWire::deserialize(deserializer).map(Self::from)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StampedClientEvent {
    pub generation: u64,
    pub event: ClientEvent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ConnectionState {
    Idle,
    Connecting,
    Connected,
    Reconnecting,
    Disconnecting,
    Failed,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectionSnapshot {
    pub generation: u64,
    pub state: ConnectionState,
}

/// Shared bounded event fan-out with loss attribution. Both the connector's
/// native client and the host-side connector facade use the same ordering and
/// lag semantics.
#[derive(Clone)]
pub struct ClientEventSender {
    legacy: tokio::sync::broadcast::Sender<ClientEvent>,
    stamped: tokio::sync::broadcast::Sender<StampedClientEvent>,
    loss: LossTracker,
}

impl ClientEventSender {
    pub fn new() -> Self {
        Self {
            legacy: tokio::sync::broadcast::channel(512).0,
            stamped: tokio::sync::broadcast::channel(512).0,
            loss: LossTracker::default(),
        }
    }

    pub fn send(&self, generation: u64, event: ClientEvent) {
        // Preserve the public stream for existing consumers. With no legacy
        // consumers, avoid retaining a second copy of every event.
        if self.legacy.receiver_count() > 0 {
            let _ = self.legacy.send(event.clone());
        }
        self.loss.send(&self.stamped, generation, event);
    }

    pub fn subscribe(&self) -> tokio::sync::broadcast::Receiver<ClientEvent> {
        self.legacy.subscribe()
    }

    pub fn subscribe_stamped(&self) -> tokio::sync::broadcast::Receiver<StampedClientEvent> {
        self.stamped.subscribe()
    }

    pub fn subscribe_stamped_with_loss(&self) -> TrackedReceiver {
        self.loss.subscribe(&self.stamped)
    }
}

impl Default for ClientEventSender {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PickRequest {
    pub session_cookie: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChannelsRequest {
    pub session_cookie: String,
    pub keyword: String,
    pub offset: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreatorRoomRequest {
    pub creator: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectedResponse {
    pub generation: u64,
    pub info: ConnectionInfoWire,
    pub snapshot: ConnectionSnapshot,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SnapshotResponse {
    pub snapshot: ConnectionSnapshot,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChannelsResponse {
    pub rooms: Vec<discovery::LiveRoom>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreatorRoomResponse {
    pub room_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DrainEventsResponse {
    #[serde(default)]
    pub events: Vec<StampedClientEvent>,
    pub snapshot: ConnectionSnapshot,
}

/// Application-level connector failure. Transport/protocol failure still uses
/// the plugin loader error channel; this value preserves typed live errors.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "domain", rename_all = "camelCase")]
pub enum ConnectorActionError {
    Tiktok { error: TikTokError },
    Discovery { error: discovery::DiscoveryFailure },
}

impl std::fmt::Display for ConnectorActionError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Tiktok { error } => write!(formatter, "{error}"),
            Self::Discovery { error } => write!(formatter, "{error}"),
        }
    }
}

impl From<TikTokError> for ConnectorActionError {
    fn from(error: TikTokError) -> Self {
        Self::Tiktok { error }
    }
}

impl From<discovery::DiscoveryFailure> for ConnectorActionError {
    fn from(error: discovery::DiscoveryFailure) -> Self {
        Self::Discovery { error }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "status", content = "payload", rename_all = "camelCase")]
pub enum ConnectorActionResult<T> {
    Ok(T),
    Err(ConnectorActionError),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn connection_wire_preserves_native_only_provenance() {
        let info = ConnectionInfo {
            unique_id: "creator".into(),
            verified_creator: Some("creator".into()),
            room_id: "room".into(),
            title: "title".into(),
            nickname: "nick".into(),
            avatar_url: None,
            viewers: 1,
            total_users: 2,
            gifts: vec![GiftInfo {
                id: "1".into(),
                name: "Rose".into(),
                diamond_count: 1,
                icon_url: None,
                streakable: true,
            }],
        };
        let encoded = serde_json::to_value(ClientEvent::Connected(info)).unwrap();
        let decoded: ClientEvent = serde_json::from_value(encoded).unwrap();
        let ClientEvent::Connected(decoded) = decoded else {
            panic!("expected connected event");
        };
        assert_eq!(decoded.verified_creator.as_deref(), Some("creator"));
        assert!(decoded.gifts[0].streakable);
    }

    #[test]
    fn tiktok_error_round_trips_rate_limit_budget() {
        let error = TikTokError::RateLimited {
            retry_after: Some(Duration::from_millis(1500)),
        };
        let decoded: TikTokError =
            serde_json::from_value(serde_json::to_value(&error).unwrap()).unwrap();
        assert_eq!(decoded, error);
    }
}
