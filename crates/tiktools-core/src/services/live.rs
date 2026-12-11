#[cfg(not(feature = "native-tiktok"))]
use std::sync::atomic::{AtomicBool, Ordering};

#[cfg(feature = "native-tiktok")]
use std::sync::atomic::AtomicBool;
#[cfg(feature = "native-tiktok")]
use std::sync::{Arc, RwLock};
#[cfg(feature = "native-tiktok")]
use std::time::Duration;

#[cfg(feature = "native-tiktok")]
use serde::de::DeserializeOwned;
#[cfg(feature = "native-tiktok")]
use serde::Serialize;
#[cfg(feature = "native-tiktok")]
use serde_json::json;
#[cfg(feature = "native-tiktok")]
use tiktools_plugin_loader::PluginManager;
#[cfg(feature = "native-tiktok")]
use tiktools_tiktok::{
    ChannelsRequest, ChannelsResponse, ConnectRequest, ConnectedResponse, ConnectionInfo,
    ConnectionSnapshot, ConnectionState, ConnectorActionError, ConnectorActionResult,
    CreatorRoomRequest, CreatorRoomResponse, DrainEventsResponse, PickRequest, SnapshotResponse,
    TikTokError, TIKTOK_CHANNELS_ACTION, TIKTOK_CONNECTOR_PLUGIN_ID, TIKTOK_CONNECT_ACTION,
    TIKTOK_CREATOR_ROOM_ACTION, TIKTOK_DISCONNECT_ACTION, TIKTOK_DRAIN_EVENTS_ACTION,
    TIKTOK_PICK_ACTION,
};

/// Owns the live transport boundary without exposing a desktop or WebView
/// type. The production transport is the builtin connector process; this
/// service recreates the native client's generation, event and loss semantics
/// inside the host so the rest of the live pipeline remains unchanged.
pub struct LiveService {
    #[cfg(not(feature = "native-tiktok"))]
    connected: AtomicBool,
    #[cfg(feature = "native-tiktok")]
    client: Arc<PluginTikTokClient>,
    #[cfg(all(test, feature = "native-tiktok"))]
    snapshot_override: std::sync::RwLock<Option<tiktools_tiktok::ConnectionSnapshot>>,
}

#[cfg(feature = "native-tiktok")]
struct PluginTikTokClient {
    invoker: crate::plugin_invoker::PluginInvoker,
    events: tiktools_tiktok::ClientEventSender,
    snapshot: RwLock<ConnectionSnapshot>,
    worker_generation: RwLock<Option<(u64, u64)>>,
    drain_started: AtomicBool,
}

#[cfg(feature = "native-tiktok")]
impl PluginTikTokClient {
    fn new(plugins: Arc<PluginManager>) -> Self {
        Self {
            invoker: crate::plugin_invoker::PluginInvoker::new(plugins),
            events: tiktools_tiktok::ClientEventSender::new(),
            snapshot: RwLock::new(ConnectionSnapshot {
                generation: 0,
                state: ConnectionState::Idle,
            }),
            worker_generation: RwLock::new(None),
            drain_started: AtomicBool::new(false),
        }
    }

    fn snapshot(&self) -> ConnectionSnapshot {
        *self
            .snapshot
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn set_snapshot(&self, snapshot: ConnectionSnapshot) {
        *self
            .snapshot
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = snapshot;
    }

    /// Tracks the loader worker token and returns the host generation offset
    /// for events produced by that process. Connector generations restart at
    /// zero when the child restarts; host live generations must remain
    /// monotonic because they fence ingress and durable attribution.
    fn note_worker_generation(&self, generation: u64) -> u64 {
        let (base, restarted) = {
            let mut current = self
                .worker_generation
                .write()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if let Some((existing, base)) = *current {
                if existing == generation {
                    (base, false)
                } else {
                    let base = self.snapshot().generation;
                    *current = Some((generation, base));
                    (base, true)
                }
            } else {
                *current = Some((generation, 0));
                (0, false)
            }
        };
        if restarted {
            let snapshot = self.snapshot();
            if matches!(
                snapshot.state,
                ConnectionState::Connecting
                    | ConnectionState::Connected
                    | ConnectionState::Reconnecting
            ) {
                // The child process owned the socket. A worker restart is a
                // connection loss even when the child had no time to emit a
                // graceful disconnect before dying.
                self.events.send(
                    snapshot.generation,
                    tiktools_tiktok::ClientEvent::Disconnected {
                        reason: "TikTok connector process restarted".into(),
                    },
                );
                self.set_snapshot(ConnectionSnapshot {
                    generation: snapshot.generation,
                    state: ConnectionState::Failed,
                });
            }
        }
        base
    }

    fn translate_snapshot(base: u64, mut snapshot: ConnectionSnapshot) -> ConnectionSnapshot {
        snapshot.generation = snapshot.generation.saturating_add(base);
        snapshot
    }

    fn translate_event(
        base: u64,
        mut stamped: tiktools_tiktok::StampedClientEvent,
    ) -> tiktools_tiktok::StampedClientEvent {
        stamped.generation = stamped.generation.saturating_add(base);
        if let tiktools_tiktok::ClientEvent::TransportGap {
            generations: Some(generations),
            ..
        } = &mut stamped.event
        {
            for generation in generations {
                generation.generation = generation.generation.saturating_add(base);
            }
        }
        stamped
    }

    async fn call_action<Request, Response>(
        &self,
        action: &str,
        request: &Request,
        timeout: Duration,
    ) -> Result<(u64, Response), ConnectorActionError>
    where
        Request: Serialize + ?Sized,
        Response: DeserializeOwned,
    {
        let config = serde_json::to_value(request).map_err(|error| {
            ConnectorActionError::from(TikTokError::Task(format!(
                "could not encode connector request: {error}"
            )))
        })?;
        let call = json!({
            "type": "action",
            "action": {
                "typeId": action,
                "config": config,
            },
            "event": {},
        });
        let (worker, response) = self
            .invoker
            .call_identified(TIKTOK_CONNECTOR_PLUGIN_ID, &call, timeout)
            .await
            .map_err(|error| {
                ConnectorActionError::from(TikTokError::Task(format!(
                    "TikTok connector unavailable: {error}"
                )))
            })?;
        let base = self.note_worker_generation(worker);
        let result = response.get("result").cloned().ok_or_else(|| {
            ConnectorActionError::from(TikTokError::Task(
                "TikTok connector returned no structured result".into(),
            ))
        })?;
        let result: ConnectorActionResult<Response> =
            serde_json::from_value(result).map_err(|error| {
                ConnectorActionError::from(TikTokError::Task(format!(
                    "TikTok connector returned an invalid result: {error}"
                )))
            })?;
        match result {
            ConnectorActionResult::Ok(response) => Ok((base, response)),
            ConnectorActionResult::Err(error) => Err(error),
        }
    }

    fn ensure_drain_task(self: &Arc<Self>) {
        if self
            .drain_started
            .swap(true, std::sync::atomic::Ordering::AcqRel)
        {
            return;
        }
        let weak = Arc::downgrade(self);
        tokio::spawn(async move {
            loop {
                let Some(client) = weak.upgrade() else {
                    break;
                };
                match client.drain_once().await {
                    Ok(0) => {
                        let delay = if client.snapshot().state == ConnectionState::Connected {
                            Duration::from_millis(25)
                        } else {
                            Duration::from_secs(1)
                        };
                        tokio::time::sleep(delay).await;
                    }
                    Ok(_) => {
                        // A full batch can have more events waiting in the
                        // connector queue; drain it before sleeping.
                        tokio::task::yield_now().await;
                    }
                    Err(error) => {
                        tracing::debug!(%error, "TikTok connector event drain failed");
                        tokio::time::sleep(Duration::from_millis(500)).await;
                    }
                }
            }
        });
    }

    async fn drain_once(&self) -> Result<usize, ConnectorActionError> {
        let (base, response): (u64, DrainEventsResponse) = self
            .call_action(
                TIKTOK_DRAIN_EVENTS_ACTION,
                &serde_json::json!({}),
                Duration::from_secs(5),
            )
            .await?;
        self.set_snapshot(Self::translate_snapshot(base, response.snapshot));
        let count = response.events.len();
        for event in response.events {
            let event = Self::translate_event(base, event);
            self.events.send(event.generation, event.event);
        }
        Ok(count)
    }
}

#[cfg(feature = "native-tiktok")]
fn as_tiktok_error(error: ConnectorActionError) -> TikTokError {
    match error {
        ConnectorActionError::Tiktok { error } => error,
        ConnectorActionError::Discovery { error } => TikTokError::Discovery(error.message),
    }
}

#[cfg(feature = "native-tiktok")]
fn as_discovery_error(error: ConnectorActionError) -> tiktools_tiktok::discovery::DiscoveryFailure {
    use tiktools_tiktok::discovery::{DiscoveryFailure, DiscoveryFailureKind};
    match error {
        ConnectorActionError::Discovery { error } => error,
        ConnectorActionError::Tiktok { error } => DiscoveryFailure {
            kind: if matches!(error, TikTokError::RateLimited { .. }) {
                DiscoveryFailureKind::RateLimited
            } else {
                DiscoveryFailureKind::Transport
            },
            message: error.to_string(),
        },
    }
}

impl Default for LiveService {
    fn default() -> Self {
        Self::new()
    }
}

impl LiveService {
    pub fn new() -> Self {
        #[cfg(feature = "native-tiktok")]
        {
            Self::with_native_config(NativeConfig)
        }
        #[cfg(not(feature = "native-tiktok"))]
        {
            Self::with_native_config(NativeConfig)
        }
    }

    #[cfg(feature = "native-tiktok")]
    pub fn with_plugins(plugins: Arc<PluginManager>) -> Self {
        Self {
            client: Arc::new(PluginTikTokClient::new(plugins)),
            #[cfg(test)]
            snapshot_override: std::sync::RwLock::new(None),
        }
    }

    #[cfg(feature = "native-tiktok")]
    pub fn with_native_config(_config: NativeConfig) -> Self {
        // Tests and unusual embedders can still construct the service without
        // an inventory; connector calls then fail closed as unavailable.
        Self::with_plugins(Arc::new(PluginManager::new(Vec::new())))
    }

    #[cfg(not(feature = "native-tiktok"))]
    pub fn with_native_config(_config: NativeConfig) -> Self {
        Self {
            connected: AtomicBool::new(false),
        }
    }

    pub fn is_connected(&self) -> bool {
        #[cfg(feature = "native-tiktok")]
        {
            self.connection_snapshot().state == tiktools_tiktok::ConnectionState::Connected
        }
        #[cfg(not(feature = "native-tiktok"))]
        {
            self.connected.load(Ordering::Acquire)
        }
    }

    #[cfg(feature = "native-tiktok")]
    pub fn subscribe(&self) -> tokio::sync::broadcast::Receiver<tiktools_tiktok::ClientEvent> {
        self.client.events.subscribe()
    }

    #[cfg(feature = "native-tiktok")]
    pub(crate) fn subscribe_stamped_with_loss(&self) -> tiktools_tiktok::TrackedReceiver {
        self.client.events.subscribe_stamped_with_loss()
    }

    #[cfg(feature = "native-tiktok")]
    pub fn connection_snapshot(&self) -> tiktools_tiktok::ConnectionSnapshot {
        #[cfg(test)]
        if let Some(snapshot) = *self
            .snapshot_override
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
        {
            return snapshot;
        }
        self.client.snapshot()
    }

    #[cfg(all(test, feature = "native-tiktok"))]
    pub(crate) fn set_connection_snapshot_for_test(
        &self,
        snapshot: tiktools_tiktok::ConnectionSnapshot,
    ) {
        *self
            .snapshot_override
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(snapshot);
    }

    #[cfg(feature = "native-tiktok")]
    pub async fn connect(&self, request: ConnectRequest) -> Result<ConnectionInfo, TikTokError> {
        self.connect_generation(request).await.map(|(_, info)| info)
    }

    #[cfg(feature = "native-tiktok")]
    pub(crate) async fn connect_generation(
        &self,
        request: ConnectRequest,
    ) -> Result<(u64, ConnectionInfo), TikTokError> {
        let (base, mut response): (u64, ConnectedResponse) = self
            .client
            .call_action(TIKTOK_CONNECT_ACTION, &request, Duration::from_secs(75))
            .await
            .map_err(as_tiktok_error)?;
        response.generation = response.generation.saturating_add(base);
        response.snapshot = PluginTikTokClient::translate_snapshot(base, response.snapshot);
        self.client.set_snapshot(response.snapshot);
        // The native client broadcasts Connected before completing connect.
        // Drain once before answering so a control-plane caller that reads
        // status immediately observes the same ordering across the process
        // boundary; the background drain keeps subsequent events flowing.
        if let Err(error) = self.client.drain_once().await {
            tracing::debug!(%error, "initial TikTok connector event drain failed");
        }
        self.client.ensure_drain_task();
        Ok((response.generation, response.info.into()))
    }

    #[cfg(feature = "native-tiktok")]
    pub(crate) async fn pick_generation(
        &self,
        session_cookie: String,
    ) -> Result<(u64, ConnectionInfo), TikTokError> {
        let (base, mut response): (u64, ConnectedResponse) = self
            .client
            .call_action(
                TIKTOK_PICK_ACTION,
                &PickRequest { session_cookie },
                Duration::from_secs(75),
            )
            .await
            .map_err(as_tiktok_error)?;
        response.generation = response.generation.saturating_add(base);
        response.snapshot = PluginTikTokClient::translate_snapshot(base, response.snapshot);
        self.client.set_snapshot(response.snapshot);
        // The native client broadcasts Connected before completing connect.
        // Drain once before answering so a control-plane caller that reads
        // status immediately observes the same ordering across the process
        // boundary; the background drain keeps subsequent events flowing.
        if let Err(error) = self.client.drain_once().await {
            tracing::debug!(%error, "initial TikTok connector event drain failed");
        }
        self.client.ensure_drain_task();
        Ok((response.generation, response.info.into()))
    }

    #[cfg(feature = "native-tiktok")]
    pub async fn live_channels_page(
        &self,
        session_cookie: &str,
        keyword: &str,
        offset: usize,
    ) -> Result<
        Vec<tiktools_tiktok::discovery::LiveRoom>,
        tiktools_tiktok::discovery::DiscoveryFailure,
    > {
        let (_base, response): (u64, ChannelsResponse) = self
            .client
            .call_action(
                TIKTOK_CHANNELS_ACTION,
                &ChannelsRequest {
                    session_cookie: session_cookie.to_owned(),
                    keyword: keyword.to_owned(),
                    offset,
                },
                Duration::from_secs(30),
            )
            .await
            .map_err(as_discovery_error)?;
        Ok(response.rooms)
    }

    #[cfg(feature = "native-tiktok")]
    pub async fn creator_live_room(&self, creator: &str) -> Result<Option<String>, TikTokError> {
        let (_base, response): (u64, CreatorRoomResponse) = self
            .client
            .call_action(
                TIKTOK_CREATOR_ROOM_ACTION,
                &CreatorRoomRequest {
                    creator: creator.to_owned(),
                },
                Duration::from_secs(30),
            )
            .await
            .map_err(as_tiktok_error)?;
        Ok(response.room_id)
    }

    pub async fn disconnect(&self) {
        #[cfg(feature = "native-tiktok")]
        match self
            .client
            .call_action(
                TIKTOK_DISCONNECT_ACTION,
                &serde_json::json!({}),
                Duration::from_secs(15),
            )
            .await
        {
            Ok::<(u64, SnapshotResponse), _>((base, response)) => {
                self.client
                    .set_snapshot(PluginTikTokClient::translate_snapshot(
                        base,
                        response.snapshot,
                    ))
            }
            Err(error) => {
                tracing::debug!(%error, "TikTok connector disconnect failed")
            }
        }
        #[cfg(not(feature = "native-tiktok"))]
        self.connected.store(false, Ordering::Release);
    }
}

#[cfg(feature = "native-tiktok")]
#[derive(Default)]
pub struct NativeConfig;

#[cfg(not(feature = "native-tiktok"))]
#[derive(Default)]
pub struct NativeConfig;

#[cfg(all(test, feature = "native-tiktok"))]
mod tests {
    use super::*;

    #[test]
    fn worker_restart_offsets_connector_generations_without_reusing_live_generations() {
        let client = PluginTikTokClient::new(Arc::new(PluginManager::new(Vec::new())));
        let mut events = client.events.subscribe();
        assert_eq!(client.note_worker_generation(1), 0);
        client.set_snapshot(ConnectionSnapshot {
            generation: 1,
            state: ConnectionState::Connected,
        });

        assert_eq!(client.note_worker_generation(2), 1);
        assert!(matches!(
            events.try_recv(),
            Ok(tiktools_tiktok::ClientEvent::Disconnected { .. })
        ));
        let snapshot = client.snapshot();
        assert_eq!(snapshot.generation, 1);
        assert_eq!(snapshot.state, ConnectionState::Failed);

        let connector_snapshot = ConnectionSnapshot {
            generation: 1,
            state: ConnectionState::Connected,
        };
        assert_eq!(
            PluginTikTokClient::translate_snapshot(1, connector_snapshot).generation,
            2
        );
    }

    #[test]
    fn transport_gap_loss_generations_follow_the_worker_epoch() {
        let stamped = PluginTikTokClient::translate_event(
            7,
            tiktools_tiktok::StampedClientEvent {
                generation: 2,
                event: tiktools_tiktok::ClientEvent::TransportGap {
                    count: 3,
                    generations: Some(vec![tiktools_tiktok::LostGeneration {
                        generation: 2,
                        creator: Some("creator".into()),
                    }]),
                },
            },
        );
        assert_eq!(stamped.generation, 9);
        let tiktools_tiktok::ClientEvent::TransportGap {
            generations: Some(generations),
            ..
        } = stamped.event
        else {
            panic!("expected transport gap");
        };
        assert_eq!(generations[0].generation, 9);
    }
}
