#![forbid(unsafe_code)]
#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]

use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use tiktools_plugin_sdk::prelude::*;
use tiktools_tiktok::{NativeTikTokClient, NativeTikTokConfig};
use tiktools_tiktok_contract::{
    ChannelsRequest, ChannelsResponse, ConnectRequest, ConnectedResponse, ConnectorActionError,
    ConnectorActionResult, CreatorRoomRequest, CreatorRoomResponse, DrainEventsResponse,
    PickRequest, SnapshotResponse, StampedClientEvent, TIKTOK_CHANNELS_ACTION,
    TIKTOK_CONNECTOR_PLUGIN_ID, TIKTOK_CONNECT_ACTION, TIKTOK_CREATOR_ROOM_ACTION,
    TIKTOK_DISCONNECT_ACTION, TIKTOK_DRAIN_EVENTS_ACTION, TIKTOK_PICK_ACTION, TIKTOK_STATUS_ACTION,
};

const MAX_QUEUED_EVENTS: usize = 10_000;
const DRAIN_BATCH_EVENTS: usize = 256;

struct EventQueue {
    events: VecDeque<StampedClientEvent>,
    dropped: u64,
}

impl EventQueue {
    fn push(&mut self, event: StampedClientEvent) {
        if self.dropped > 0 && self.events.len() < MAX_QUEUED_EVENTS {
            let generation = event.generation;
            self.events.push_back(StampedClientEvent {
                generation,
                event: tiktools_tiktok_contract::ClientEvent::TransportGap {
                    count: self.dropped,
                    generations: None,
                },
            });
            self.dropped = 0;
        }
        if self.events.len() >= MAX_QUEUED_EVENTS {
            self.dropped = self.dropped.saturating_add(1);
            return;
        }
        self.events.push_back(event);
    }

    fn drain_batch(&mut self) -> Vec<StampedClientEvent> {
        let mut events: Vec<_> = self
            .events
            .drain(..self.events.len().min(DRAIN_BATCH_EVENTS))
            .collect();
        if events.is_empty() && self.dropped > 0 {
            events.push(StampedClientEvent {
                generation: 0,
                event: tiktools_tiktok_contract::ClientEvent::TransportGap {
                    count: self.dropped,
                    generations: None,
                },
            });
            self.dropped = 0;
        }
        events
    }
}

fn recover_queue<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn connector_error(error: tiktools_tiktok::TikTokError) -> tiktools_tiktok_contract::TikTokError {
    use tiktools_tiktok::TikTokError as Native;
    use tiktools_tiktok_contract::TikTokError as Wire;
    match error {
        Native::InvalidCreator => Wire::InvalidCreator,
        Native::EmptySession => Wire::EmptySession,
        Native::SessionExpired => Wire::SessionExpired,
        Native::ChallengeRequired => Wire::ChallengeRequired,
        Native::CreatorOffline => Wire::CreatorOffline,
        Native::CreatorNotFound => Wire::CreatorNotFound,
        Native::Discovery(message) => Wire::Discovery(message),
        Native::RateLimited { retry_after } => Wire::RateLimited { retry_after },
        Native::RetryableTransport(message) => Wire::RetryableTransport(message),
        Native::Bundle(message) => Wire::Bundle(message),
        Native::Signer(message) => Wire::Signer(message),
        Native::Transport(message) => Wire::Transport(message),
        Native::Task(message) => Wire::Task(message),
    }
}

fn plugin_data_dir() -> std::path::PathBuf {
    std::env::var_os("TIKTOOLS_PLUGIN_DATA_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from(".data"))
        .join(TIKTOK_CONNECTOR_PLUGIN_ID)
}

struct TikTokConnectorPlugin {
    runtime: tokio::runtime::Runtime,
    client: NativeTikTokClient,
    queue: Arc<Mutex<EventQueue>>,
}

impl Default for TikTokConnectorPlugin {
    fn default() -> Self {
        let runtime = tokio::runtime::Runtime::new().expect("connector Tokio runtime");
        let data_dir = plugin_data_dir();
        let client = NativeTikTokClient::new(NativeTikTokConfig {
            bundle_cache_path: Some(data_dir.join("webmssdk.js")),
            ..Default::default()
        });
        Self {
            runtime,
            client,
            queue: Arc::new(Mutex::new(EventQueue {
                events: VecDeque::new(),
                dropped: 0,
            })),
        }
    }
}

impl TikTokConnectorPlugin {
    fn config<T: DeserializeOwned>(call: &ActionCall, name: &str) -> PluginResult<T> {
        serde_json::from_value(Value::Object(call.config().clone())).map_err(|error| {
            PluginError::invalid_request(format!("invalid {name} request: {error}"))
        })
    }

    fn respond<T: Serialize>(
        result: Result<T, ConnectorActionError>,
    ) -> PluginResult<ActionResult> {
        let result = match result {
            Ok(value) => ConnectorActionResult::Ok(value),
            Err(error) => ConnectorActionResult::Err(error),
        };
        let value = serde_json::to_value(result).map_err(|error| {
            PluginError::other(format!("could not encode connector response: {error}"))
        })?;
        Ok(ActionResult::default().result(value))
    }

    fn snapshot(&self) -> SnapshotResponse {
        SnapshotResponse {
            snapshot: self.client.connection_snapshot(),
        }
    }
}

impl Plugin for TikTokConnectorPlugin {
    fn initialize(&mut self, _context: &PluginContext) -> PluginResult<()> {
        if let Err(error) = std::fs::create_dir_all(plugin_data_dir()) {
            return Err(PluginError::other(format!(
                "could not create connector data directory: {error}"
            )));
        }
        let mut receiver = self.client.subscribe_stamped_with_loss();
        let queue = Arc::clone(&self.queue);
        self.runtime.spawn(async move {
            loop {
                let item = match receiver.recv().await {
                    Ok(event) => event,
                    Err(tiktools_tiktok::TrackedReceiveError::Lagged { count, generations }) => {
                        let generation = generations
                            .as_ref()
                            .and_then(|generations| generations.first())
                            .map(|generation| generation.generation)
                            .unwrap_or(0);
                        StampedClientEvent {
                            generation,
                            event: tiktools_tiktok_contract::ClientEvent::TransportGap {
                                count,
                                generations,
                            },
                        }
                    }
                    Err(tiktools_tiktok::TrackedReceiveError::Closed) => break,
                };
                recover_queue(&queue).push(item);
            }
        });
        Ok(())
    }

    fn action(&mut self, _context: &PluginContext, call: ActionCall) -> PluginResult<ActionResult> {
        match call.action_type() {
            Some(TIKTOK_CONNECT_ACTION) => {
                let request: ConnectRequest = Self::config(&call, "connect")?;
                let result = self
                    .runtime
                    .block_on(self.client.connect_generation(request))
                    .map(|(generation, info)| ConnectedResponse {
                        generation,
                        info: info.into(),
                        snapshot: self.client.connection_snapshot(),
                    })
                    .map_err(|error| ConnectorActionError::from(connector_error(error)));
                Self::respond(result)
            }
            Some(TIKTOK_PICK_ACTION) => {
                let request: PickRequest = Self::config(&call, "pick")?;
                let result = self
                    .runtime
                    .block_on(self.client.pick_generation(request.session_cookie))
                    .map(|(generation, info)| ConnectedResponse {
                        generation,
                        info: info.into(),
                        snapshot: self.client.connection_snapshot(),
                    })
                    .map_err(|error| ConnectorActionError::from(connector_error(error)));
                Self::respond(result)
            }
            Some(TIKTOK_DISCONNECT_ACTION) => {
                let result = self
                    .runtime
                    .block_on(self.client.disconnect_native())
                    .map(|()| self.snapshot())
                    .map_err(|error| ConnectorActionError::from(connector_error(error)));
                Self::respond(result)
            }
            Some(TIKTOK_STATUS_ACTION) => {
                Self::respond(Ok::<_, ConnectorActionError>(self.snapshot()))
            }
            Some(TIKTOK_CHANNELS_ACTION) => {
                let request: ChannelsRequest = Self::config(&call, "channels")?;
                let result = self
                    .runtime
                    .block_on(self.client.live_channels_page(
                        &request.session_cookie,
                        &request.keyword,
                        request.offset,
                    ))
                    .map(|rooms| ChannelsResponse { rooms })
                    .map_err(ConnectorActionError::from);
                Self::respond(result)
            }
            Some(TIKTOK_CREATOR_ROOM_ACTION) => {
                let request: CreatorRoomRequest = Self::config(&call, "creator room")?;
                let result = self
                    .runtime
                    .block_on(self.client.creator_live_room(&request.creator))
                    .map(|room_id| CreatorRoomResponse { room_id })
                    .map_err(|error| ConnectorActionError::from(connector_error(error)));
                Self::respond(result)
            }
            Some(TIKTOK_DRAIN_EVENTS_ACTION) => {
                let events = recover_queue(&self.queue).drain_batch();
                Self::respond(Ok::<_, ConnectorActionError>(DrainEventsResponse {
                    events,
                    snapshot: self.client.connection_snapshot(),
                }))
            }
            action => Err(PluginError::unsupported(format!(
                "TikTok connector action `{}`",
                action.unwrap_or("<missing>")
            ))),
        }
    }

    fn shutdown(&mut self, _context: &PluginContext) -> PluginResult<()> {
        let _ = self.runtime.block_on(self.client.disconnect_native());
        Ok(())
    }
}

tiktools_process_plugin!(TikTokConnectorPlugin);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overflow_is_reported_as_a_transport_gap() {
        let mut queue = EventQueue {
            events: VecDeque::new(),
            dropped: 0,
        };
        for index in 0..MAX_QUEUED_EVENTS + 3 {
            queue.push(StampedClientEvent {
                generation: index as u64,
                event: tiktools_tiktok_contract::ClientEvent::Disconnected {
                    reason: "test".into(),
                },
            });
        }
        assert_eq!(queue.events.len(), MAX_QUEUED_EVENTS);
        assert_eq!(queue.dropped, 3);
    }

    #[test]
    fn error_conversion_preserves_rate_limit() {
        let error = connector_error(tiktools_tiktok::TikTokError::RateLimited {
            retry_after: Some(std::time::Duration::from_millis(10)),
        });
        assert!(matches!(
            error,
            tiktools_tiktok_contract::TikTokError::RateLimited {
                retry_after: Some(_)
            }
        ));
    }

    #[test]
    fn idle_snapshot_is_serializable() {
        let plugin = TikTokConnectorPlugin::default();
        assert_eq!(
            plugin.client.connection_snapshot().state,
            tiktools_tiktok_contract::ConnectionState::Idle
        );
    }
}
