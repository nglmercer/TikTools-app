//! Construction of the headless application service graph.
#[cfg(feature = "cloud-auth")]
use super::cloud_account;
#[cfg(all(feature = "cloud-auth", feature = "http", feature = "plugin-install"))]
use super::cloud_publisher;
#[cfg(feature = "cloud-sync")]
use super::cloud_sync;
#[cfg(feature = "persistence")]
use super::control;
#[cfg(feature = "plugin-install")]
use super::plugin_packages;
#[cfg(feature = "http")]
use super::HostMessage;
#[cfg(all(feature = "cloud-auth", feature = "http"))]
use super::{cloud_remote_host, cloud_teams};
use super::{
    collaboration, db, live_monitor, plugin_roots, services, AppCore, AppPaths, AppStateService,
    Arc, AtomicBool, AtomicU64, AutomationRuntimeState, AutomationService, BTreeMap,
    CapabilityBroker, EventBus, HostEmitter, LiveService, MediaHost, Mutex, NoopMediaHost,
    OptionSourceService, PluginManager, PluginRuntimeState, PointsService, ProcessorRuntimeState,
    RwLock, TransportHealthState,
};

impl AppCore {
    pub fn new(emitter: Arc<dyn HostEmitter>) -> Self {
        Self::with_media_host(emitter, Arc::new(NoopMediaHost))
    }

    /// Builds the core with an explicit native capability implementation.
    /// The desktop crate supplies this for file dialogs and audio output;
    /// headless callers can keep using [`AppCore::new`].
    pub fn with_media_host(emitter: Arc<dyn HostEmitter>, media: Arc<dyn MediaHost>) -> Self {
        Self::build_with_paths(
            emitter,
            media,
            AppPaths::from_environment(),
            std::env::var_os("TIKTOOLS_BUILTIN_PLUGINS_DIR").is_none(),
            #[cfg(feature = "cloud-auth")]
            None,
        )
    }

    /// Constructs an owner host with explicit application paths. Embedders and
    /// isolated network fixtures can avoid process-wide path overrides. Remote
    /// controllers use the client transport and must not construct a core.
    pub fn with_paths(
        emitter: Arc<dyn HostEmitter>,
        media: Arc<dyn MediaHost>,
        paths: AppPaths,
    ) -> Self {
        Self::build_with_paths(
            emitter,
            media,
            paths,
            false,
            #[cfg(feature = "cloud-auth")]
            None,
        )
    }

    /// Native embedders can supply an explicit Cloud account/token store (for
    /// example memory-only headless credentials). The same context observer and
    /// sync services are installed. This constructor is never a remote RPC.
    #[cfg(feature = "cloud-auth")]
    pub fn with_paths_and_cloud_auth(
        emitter: Arc<dyn HostEmitter>,
        media: Arc<dyn MediaHost>,
        paths: AppPaths,
        auth: tiktools_cloud_auth::CloudAuth,
    ) -> Self {
        Self::build_with_paths(emitter, media, paths, false, Some(auth))
    }

    fn build_with_paths(
        emitter: Arc<dyn HostEmitter>,
        media: Arc<dyn MediaHost>,
        paths: AppPaths,
        optional_default_builtin: bool,
        #[cfg(feature = "cloud-auth")] auth: Option<tiktools_cloud_auth::CloudAuth>,
    ) -> Self {
        if let Err(error) = paths.ensure_directories() {
            tracing::warn!(%error, "could not create all Rust host directories");
        }
        // Process-plugin children inherit only an explicit env contract;
        // export the resolved plugin-data root (unless the operator set
        // one) so backends read the same `<root>/<id>/settings.json` the
        // host serves. Without this the loader default (`<package>/.data`)
        // and the host default diverge and backends silently miss settings.
        if std::env::var_os("TIKTOOLS_PLUGIN_DATA_DIR").is_none() {
            std::env::set_var("TIKTOOLS_PLUGIN_DATA_DIR", paths.plugin_data.as_os_str());
        }

        let roots = runtime_plugin_roots(&paths, optional_default_builtin);
        let plugins = Arc::new(PluginManager::new(roots));
        match plugins.scan() {
            Ok(entries) => tracing::info!(count = entries.len(), "runtime plugin scan complete"),
            Err(error) => tracing::warn!(%error, "runtime plugin scan failed"),
        }

        let events = EventBus::new(256);
        #[cfg(feature = "plugin-install")]
        let packages =
            plugin_packages::PluginPackages::new(&paths, events.clone(), Arc::clone(&plugins))
                .map(Arc::new);
        #[cfg(feature = "cloud-auth")]
        let cloud = Arc::new(match auth {
            Some(auth) => cloud_account::CloudAccount::with_auth(auth, &events),
            None => cloud_account::CloudAccount::new(&paths, &events),
        });
        #[cfg(feature = "cloud-sync")]
        let sync = Arc::new(cloud_sync::CloudSync::new(&paths, cloud.auth()));
        #[cfg(all(feature = "cloud-auth", feature = "http", feature = "plugin-install"))]
        let publisher = Arc::new(cloud_publisher::CloudPublisher::new(&paths));
        #[cfg(all(feature = "cloud-auth", feature = "http"))]
        let teams = Arc::new(cloud_teams::CloudTeams::new(&paths));
        #[cfg(all(feature = "cloud-auth", feature = "http"))]
        let remote_host = Arc::new(cloud_remote_host::RemoteHostLink::default());
        #[cfg(all(feature = "cloud-auth", feature = "http"))]
        #[cfg(feature = "plugin-install")]
        if let Err(error) = &packages {
            tracing::warn!(%error, "plugin package management is unavailable");
        }
        let db = Arc::new(db::DatabaseManager::new(paths));
        let capabilities = Arc::new(CapabilityBroker::new(db.paths().plugin_data.clone()));

        let live = {
            #[cfg(feature = "native-tiktok")]
            {
                LiveService::with_plugins(Arc::clone(&plugins))
            }
            #[cfg(not(feature = "native-tiktok"))]
            {
                LiveService::new()
            }
        };

        let automation = Arc::new(AutomationService::default());
        #[cfg(feature = "persistence")]
        let plugin_activation = match db.load_behavior_runtime_approval_snapshot() {
            Ok(((snapshot, provenance), approvals)) => {
                let authorities = provenance
                    .into_iter()
                    .map(|(scope, id, p)| ((scope, id), p.into()))
                    .collect();
                automation.replace_snapshot_trusted_with_approvals(
                    &snapshot.value,
                    &snapshot.resource_versions,
                    authorities,
                    approvals,
                );
                crate::plugin_runtime::activation_from_snapshot(&snapshot.value)
            }
            Err(_) => {
                automation.quarantine();
                db.load_behavior_snapshot_versioned()
                    .map(|snapshot| {
                        crate::plugin_runtime::activation_from_snapshot(&snapshot.value)
                    })
                    .unwrap_or_default()
            }
        };
        #[cfg(not(feature = "persistence"))]
        let plugin_activation: BTreeMap<String, crate::plugin_runtime::PluginActivation> =
            BTreeMap::new();
        #[cfg(feature = "persistence")]
        let plugin_apply_quarantine = match db.plugin_apply_quarantine() {
            Ok(ids) => Some(ids),
            Err(error) => {
                tracing::warn!(%error, "plugin apply recovery is unavailable; plugin execution is blocked");
                None
            }
        };
        #[cfg(not(feature = "persistence"))]
        let plugin_apply_quarantine = Some(Default::default());
        #[cfg(feature = "http")]
        let (http_client, http_client_error) = match tiktools_plugin_sdk::http::client_builder()
            .and_then(|builder| {
                builder
                    .redirect(reqwest::redirect::Policy::none())
                    .build()
                    .map_err(|error| error.to_string())
            }) {
            Ok(client) => (Some(client), None),
            Err(error) => {
                let message = format!(
                        "HTTP automation is disabled because the hardened client could not be created: {error}"
                    );
                tracing::error!(%error, "hardened HTTP client unavailable; refusing insecure fallback");
                (None, Some(message))
            }
        };

        #[cfg(feature = "persistence")]
        let live_history_writer =
            Arc::new(db::history::writer::LiveHistoryWriter::new(Arc::clone(&db)));
        #[cfg(feature = "persistence")]
        events.set_live_history_writer(Arc::clone(&live_history_writer));
        let points = Arc::new(PointsService::new(db.clone()));
        #[cfg(feature = "native-tiktok")]
        let live_points_work = services::points_work::PointsWorkService::new(Arc::clone(&points));
        let core = Self {
            collaboration: Mutex::new(None),
            collaboration_gateway_available: AtomicBool::new(false),
            collaboration_peer_available: AtomicBool::new(false),
            coordination_events: tokio::sync::broadcast::channel(1024).0,
            coordination_streams: collaboration::StreamHub::default(),
            automation_mutations: Mutex::new(()),
            automation_write_epoch: AtomicU64::new(0),
            automation_write_settled: tokio::sync::Notify::new(),
            #[cfg(feature = "persistence")]
            coordination_gate: Mutex::new(()),
            #[cfg(all(test, feature = "persistence"))]
            approved_points_coordination_wait: Mutex::new(None),
            #[cfg(feature = "persistence")]
            owner_adoption_gate: Mutex::new(()),
            #[cfg(feature = "persistence")]
            owner_library_worker: Mutex::new(None),
            #[cfg(feature = "persistence")]
            coordination_worker: control::CoordinationWorker::default(),
            #[cfg(feature = "app-update")]
            app_updater: RwLock::new(None),
            live: Arc::new(live),
            live_monitor: live_monitor::LiveMonitor::default(),
            live_platforms: crate::live_platforms::LivePlatformService::default(),
            points,
            #[cfg(feature = "native-tiktok")]
            live_points_work,
            automation,
            #[cfg(feature = "persistence")]
            effects: services::effects::EffectJournal::open(db.clone())
                .map_err(|error| error.to_string()),
            capabilities,
            media,
            plugins,
            #[cfg(feature = "persistence")]
            analytics_writer: db::AnalyticsWriter::new(Arc::clone(&db)),
            db: db.clone(),
            app_state: Arc::new(AppStateService::default()),
            sync_origin: Mutex::new("agent".to_owned()),
            #[cfg(all(feature = "cloud-auth", feature = "persistence"))]
            automation_library_sync_gate: tokio::sync::Mutex::new(()),
            events,
            emitter,
            automation_state: AutomationRuntimeState::default(),
            #[cfg(all(feature = "persistence", feature = "native-tiktok"))]
            last_analytics_emit_at: AtomicU64::new(0),
            hotkey_sync_revision: AtomicU64::new(1),
            variable_revision_binding: fastrand::u128(..),
            hotkey_synced_revision: AtomicU64::new(0),
            last_leaderboard_emit_at: AtomicU64::new(0),
            #[cfg(feature = "http")]
            http_client,
            #[cfg(feature = "http")]
            http_client_error,
            #[cfg(feature = "native-tiktok")]
            connection_sequence: AtomicU64::new(0),
            connection_context: RwLock::new(None),
            #[cfg(feature = "native-tiktok")]
            live_pump_started: AtomicBool::new(false),
            #[cfg(feature = "native-tiktok")]
            live_admission: tokio_util::sync::CancellationToken::new(),
            #[cfg(feature = "native-tiktok")]
            live_ingress_stop: tokio_util::sync::CancellationToken::new(),
            #[cfg(feature = "native-tiktok")]
            live_shutdown_deadlines: Mutex::new(
                crate::live_events::pump::LiveShutdownDeadlines::from_env(),
            ),
            #[cfg(feature = "native-tiktok")]
            live_pump_task: Mutex::new(None),
            #[cfg(feature = "native-tiktok")]
            live_ingress_task: Mutex::new(None),
            #[cfg(feature = "native-tiktok")]
            live_ingress: crate::live_events::ingress::LiveIngressStats::default(),
            #[cfg(feature = "native-tiktok")]
            live_dedup: crate::live_events::dedup::LiveDedup::default(),
            #[cfg(feature = "native-tiktok")]
            live_totals: crate::live_events::totals::LiveTotals::default(),
            #[cfg(feature = "persistence")]
            aggregations: services::aggregations::AggregationService::restore(&db),
            #[cfg(not(feature = "persistence"))]
            aggregations: services::aggregations::AggregationService::default(),
            #[cfg(feature = "persistence")]
            competitions: services::competitions::CompetitionService::restore(&db),
            #[cfg(not(feature = "persistence"))]
            competitions: services::competitions::CompetitionService::default(),
            option_sources: OptionSourceService::new(),
            plugin_state: PluginRuntimeState {
                activation: RwLock::new(plugin_activation),
                apply_quarantine: RwLock::new(plugin_apply_quarantine),
                ..Default::default()
            },
            processor_state: ProcessorRuntimeState::default(),
            plugin_last_events: Mutex::new(BTreeMap::new()),
            plugin_event_drops: Mutex::new(BTreeMap::new()),
            plugin_delivery: Mutex::new(BTreeMap::new()),
            hotkey_sync_state: Mutex::new(crate::plugin_diagnostics::HotkeySyncState::default()),
            shutdown_started: AtomicBool::new(false),
            shutdown_finished: AtomicBool::new(false),
            shutdown_update_safe: AtomicBool::new(true),
            shutdown_complete: tokio::sync::Notify::new(),
            transport_state: TransportHealthState::default(),
            #[cfg(feature = "plugin-install")]
            packages,
            #[cfg(feature = "cloud-auth")]
            cloud,
            #[cfg(feature = "cloud-sync")]
            sync,
            #[cfg(all(feature = "cloud-auth", feature = "http", feature = "plugin-install"))]
            publisher,
            #[cfg(all(feature = "cloud-auth", feature = "http"))]
            teams,
            #[cfg(all(feature = "cloud-auth", feature = "http"))]
            remote_host,
        };
        #[cfg(feature = "http")]
        if let Some(message) = core.http_client_error.clone() {
            core.emit(HostMessage::AutomationError { message });
        }
        core.rebuild_processor_index();
        core
    }
}

/// Releases ship external plugins. An absent automatic resource directory is
/// therefore not a configured inventory root. Explicit roots, unreadable roots
/// and dangling symlinks remain mandatory and make a partial scan fail closed.
fn runtime_plugin_roots(
    paths: &AppPaths,
    optional_default_builtin: bool,
) -> Vec<tiktools_plugin_loader::PluginRoot> {
    let mut roots = plugin_roots(
        paths.builtin_plugins.clone(),
        paths.plugins.clone(),
        paths.development_plugins.clone(),
    );
    for provider in integrated_process_providers() {
        if let Some(path) = stage_integrated_process(paths, &provider) {
            insert_integrated_root(&mut roots, path);
        }
    }
    if optional_default_builtin
        && std::fs::symlink_metadata(&paths.builtin_plugins)
            .is_err_and(|error| error.kind() == std::io::ErrorKind::NotFound)
    {
        roots.retain(|root| {
            root.source != tiktools_plugin_loader::PluginSource::Builtin
                || root.path.ends_with("integrated-plugins")
        });
    }
    roots
}

fn insert_integrated_root(
    roots: &mut Vec<tiktools_plugin_loader::PluginRoot>,
    path: std::path::PathBuf,
) {
    // Later roots win an id conflict. The integrated provider must override
    // user packages that accidentally or maliciously claim its id, while a
    // development root still wins for local iteration on an integrated provider.
    if roots.iter().any(|root| root.path == path) {
        return;
    }
    let position = roots
        .iter()
        .position(|root| root.source == tiktools_plugin_loader::PluginSource::Development)
        .unwrap_or(roots.len());
    roots.insert(
        position,
        tiktools_plugin_loader::PluginRoot {
            path,
            source: tiktools_plugin_loader::PluginSource::Builtin,
        },
    );
}

/// Registration catalog for executable providers shipped with the host.
/// Adding a builtin provider is data-first: declare its stable plugin id,
/// binary and manifest here; discovery, staging, dependency order and loader
/// precedence stay shared instead of growing provider-specific host code.
#[derive(Clone, Copy)]
struct IntegratedProcessProvider {
    plugin_id: &'static str,
    binary_name: &'static str,
    binary_env: &'static str,
    manifest: fn(&str) -> serde_json::Value,
}

fn integrated_process_providers() -> Vec<IntegratedProcessProvider> {
    let mut providers = vec![IntegratedProcessProvider {
        plugin_id: tiktools_toolchain_contract::TOOLCHAIN_PLUGIN_ID,
        binary_name: tiktools_toolchain_contract::TOOLCHAIN_BINARY_NAME,
        binary_env: "TIKTOOLS_TOOLCHAIN_BIN",
        manifest: integrated_toolchain_manifest,
    }];
    #[cfg(feature = "native-tiktok")]
    providers.push(IntegratedProcessProvider {
        plugin_id: tiktools_tiktok::TIKTOK_CONNECTOR_PLUGIN_ID,
        binary_name: tiktools_tiktok::TIKTOK_CONNECTOR_BINARY_NAME,
        binary_env: "TIKTOOLS_TIKTOK_CONNECTOR_BIN",
        manifest: integrated_tiktok_connector_manifest,
    });
    providers
}

/// Stages one executable as a built-in process plugin package. The loader
/// requires every entry to canonicalize inside its package root, so the
/// executable is copied rather than symlinked. Missing development binaries
/// are non-fatal: the host starts and the capability reports unavailable.
fn stage_integrated_process(
    paths: &AppPaths,
    provider: &IntegratedProcessProvider,
) -> Option<std::path::PathBuf> {
    let plugin_id = provider.plugin_id;
    let binary = integrated_binary(provider.binary_env, provider.binary_name)?;
    let root = paths.data.join("integrated-plugins");
    let package = root.join(plugin_id);
    if let Err(error) = std::fs::create_dir_all(&package) {
        tracing::warn!(%error, path=%package.display(), plugin=%plugin_id, "could not create integrated process package");
        return None;
    }
    let name = binary.file_name()?.to_owned();
    let destination = package.join(&name);
    let refresh = match (std::fs::metadata(&binary), std::fs::metadata(&destination)) {
        (Ok(source), Ok(existing)) => {
            source.len() != existing.len()
                || source
                    .modified()
                    .ok()
                    .zip(existing.modified().ok())
                    .is_some_and(|(source, existing)| source > existing)
        }
        (Ok(_), Err(_)) => true,
        (Err(error), _) => {
            tracing::warn!(%error, path=%binary.display(), plugin=%plugin_id, "integrated process binary is unreadable");
            return None;
        }
    };
    if refresh {
        let temporary = package.join(format!("{}.new", name.to_string_lossy()));
        // Prefer a hard link in development: debug binaries are hundreds of
        // MiB and usually live on the same filesystem as TIKTOOLS_HOME. Copy
        // remains the cross-filesystem/install layout fallback.
        let staged = std::fs::hard_link(&binary, &temporary).or_else(|_| {
            std::fs::copy(&binary, &temporary)
                .map(|_| ())
                .and_then(|_| {
                    #[cfg(unix)]
                    {
                        use std::os::unix::fs::PermissionsExt;
                        std::fs::set_permissions(&temporary, std::fs::Permissions::from_mode(0o755))
                    }
                    #[cfg(not(unix))]
                    {
                        Ok(())
                    }
                })
        });
        if let Err(error) = staged {
            tracing::warn!(%error, path=%destination.display(), plugin=%plugin_id, "could not stage integrated process binary");
            let _ = std::fs::remove_file(&temporary);
            return None;
        }
        if let Err(error) = std::fs::rename(&temporary, &destination) {
            tracing::warn!(%error, path=%destination.display(), plugin=%plugin_id, "could not activate integrated process binary");
            let _ = std::fs::remove_file(&temporary);
            return None;
        }
    }
    let manifest = (provider.manifest)(&name.to_string_lossy());
    let manifest = serde_json::to_string_pretty(&manifest).ok()?;
    let manifest_path = package.join("plugin.json");
    if std::fs::read_to_string(&manifest_path).ok().as_deref() != Some(manifest.as_str()) {
        if let Err(error) = std::fs::write(&manifest_path, manifest) {
            tracing::warn!(%error, path=%manifest_path.display(), plugin=%plugin_id, "could not write integrated process manifest");
            return None;
        }
    }
    Some(root)
}

fn integrated_toolchain_manifest(entry_name: &str) -> serde_json::Value {
    serde_json::json!({
        "schemaVersion": 2,
        "id": tiktools_toolchain_contract::TOOLCHAIN_PLUGIN_ID,
        "name": "TikTools Toolchain",
        "version": env!("CARGO_PKG_VERSION"),
        "publisher": "tiktools",
        "license": "MIT",
        "description": "Integrated Vue and utility CSS compiler provider.",
        "runtime": "process",
        "trust": "trusted",
        "entry": entry_name,
        "protocolVersion": tiktools_plugin_api::TIKTOOLS_PLUGIN_PROTOCOL_VERSION,
        "capabilities": [],
        "tags": ["integrated"],
        "actionTypes": [
            {
                "id": tiktools_toolchain_contract::COMPILE_WIDGET_ACTION,
                "title": {"default": "Compile widget"},
            },
            {
                "id": tiktools_toolchain_contract::COMPILE_PLUGIN_ARTIFACTS_ACTION,
                "title": {"default": "Compile plugin artifacts"},
            },
        ],
    })
}

#[cfg(feature = "native-tiktok")]
fn integrated_tiktok_connector_manifest(entry_name: &str) -> serde_json::Value {
    serde_json::json!({
        "schemaVersion": 2,
        "id": tiktools_tiktok::TIKTOK_CONNECTOR_PLUGIN_ID,
        "name": "TikTok Connector",
        "version": env!("CARGO_PKG_VERSION"),
        "publisher": "tiktools",
        "license": "MIT",
        "description": "Integrated TikTok LIVE connection provider.",
        "runtime": "process",
        "trust": "trusted",
        "entry": entry_name,
        "protocolVersion": tiktools_plugin_api::TIKTOOLS_PLUGIN_PROTOCOL_VERSION,
        "capabilities": [],
        "tags": ["integrated"],
        "actionTypes": [
            {
                "id": tiktools_tiktok::TIKTOK_CONNECT_ACTION,
                "title": {"default": "Connect to TikTok LIVE"},
            },
            {
                "id": tiktools_tiktok::TIKTOK_DISCONNECT_ACTION,
                "title": {"default": "Disconnect from TikTok LIVE"},
            },
            {
                "id": tiktools_tiktok::TIKTOK_PICK_ACTION,
                "title": {"default": "Pick a TikTok LIVE room"},
            },
            {
                "id": tiktools_tiktok::TIKTOK_CHANNELS_ACTION,
                "title": {"default": "Browse TikTok LIVE rooms"},
            },
            {
                "id": tiktools_tiktok::TIKTOK_CREATOR_ROOM_ACTION,
                "title": {"default": "Resolve creator room"},
            },
            {
                "id": tiktools_tiktok::TIKTOK_DRAIN_EVENTS_ACTION,
                "title": {"default": "Drain TikTok LIVE events"},
            },
            {
                "id": tiktools_tiktok::TIKTOK_STATUS_ACTION,
                "title": {"default": "Read TikTok connector status"},
            },
        ],
    })
}

fn integrated_binary(binary_env: &str, binary_name: &str) -> Option<std::path::PathBuf> {
    let executable = if cfg!(windows) {
        format!("{binary_name}.exe")
    } else {
        binary_name.to_owned()
    };
    if let Some(configured) = std::env::var_os(binary_env) {
        let path = std::path::PathBuf::from(configured);
        if path.is_file() {
            return Some(path);
        }
        tracing::warn!(path=%path.display(), env=%binary_env, "integrated binary override does not name a file");
    }
    let mut candidates = Vec::new();
    if let Ok(current) = std::env::current_exe() {
        if let Some(directory) = current.parent() {
            candidates.push(crate::paths::resource_path(directory, &executable));
            if directory.file_name().is_some_and(|name| name == "deps") {
                if let Some(parent) = directory.parent() {
                    candidates.push(parent.join(&executable));
                }
            }
        }
    }
    candidates.push(
        std::path::PathBuf::from("target")
            .join(if cfg!(debug_assertions) {
                "debug"
            } else {
                "release"
            })
            .join(&executable),
    );
    candidates.into_iter().find(|path| path.is_file())
}

#[cfg(test)]
mod inventory_root_tests {
    use super::*;
    #[test]
    fn only_the_absent_automatic_builtin_root_is_optional() {
        let root = std::env::temp_dir().join(format!(
            "tiktools-roots-{}-{}",
            std::process::id(),
            fastrand::u64(..)
        ));
        let paths = AppPaths {
            data: root.join("data"),
            plugins: root.join("plugins"),
            plugin_data: root.join("plugin-data"),
            builtin_plugins: root.join("builtins"),
            development_plugins: Some(root.join("development")),
            logs: root.join("logs"),
            temp: root.join("temp"),
            root: root.clone(),
        };
        assert_eq!(runtime_plugin_roots(&paths, false).len(), 3);
        let automatic = runtime_plugin_roots(&paths, true);
        assert_eq!(automatic.len(), 2);
        assert!(automatic.iter().any(|entry| entry.path == paths.plugins));
        assert!(automatic
            .iter()
            .any(|entry| Some(&entry.path) == paths.development_plugins.as_ref()));
        std::fs::create_dir_all(&paths.builtin_plugins).unwrap();
        assert_eq!(runtime_plugin_roots(&paths, true).len(), 3);
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn integrated_toolchain_manifest_uses_a_string_entry_and_parses() {
        let manifest = integrated_toolchain_manifest("tiktools-toolchain");
        assert_eq!(
            manifest.get("entry").and_then(serde_json::Value::as_str),
            Some("tiktools-toolchain")
        );
        tiktools_plugin_api::PluginManifest::from_json_str(&manifest.to_string()).unwrap();
    }
    #[cfg(feature = "native-tiktok")]
    #[test]
    fn integrated_tiktok_connector_manifest_uses_a_string_entry_and_parses() {
        let manifest = integrated_tiktok_connector_manifest("tiktools-tiktok-connector");
        assert_eq!(
            manifest.get("entry").and_then(serde_json::Value::as_str),
            Some("tiktools-tiktok-connector")
        );
        tiktools_plugin_api::PluginManifest::from_json_str(&manifest.to_string()).unwrap();
    }

    #[test]
    fn integrated_process_providers_have_unique_stable_ids() {
        let providers = integrated_process_providers();
        assert!(
            providers
                .iter()
                .any(|provider| provider.plugin_id
                    == tiktools_toolchain_contract::TOOLCHAIN_PLUGIN_ID)
        );
        #[cfg(feature = "native-tiktok")]
        assert!(providers
            .iter()
            .any(|provider| provider.plugin_id == tiktools_tiktok::TIKTOK_CONNECTOR_PLUGIN_ID));
        let mut ids = providers
            .iter()
            .map(|provider| provider.plugin_id)
            .collect::<Vec<_>>();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), providers.len());
    }

    #[test]
    fn integrated_root_overrides_user_but_not_development_roots() {
        let mut roots = vec![
            tiktools_plugin_loader::PluginRoot {
                path: std::path::PathBuf::from("builtin"),
                source: tiktools_plugin_loader::PluginSource::Builtin,
            },
            tiktools_plugin_loader::PluginRoot {
                path: std::path::PathBuf::from("user"),
                source: tiktools_plugin_loader::PluginSource::User,
            },
            tiktools_plugin_loader::PluginRoot {
                path: std::path::PathBuf::from("development"),
                source: tiktools_plugin_loader::PluginSource::Development,
            },
        ];
        insert_integrated_root(&mut roots, std::path::PathBuf::from("integrated"));
        let order: Vec<_> = roots
            .iter()
            .map(|root| {
                root.path
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        assert_eq!(order, ["builtin", "user", "integrated", "development"]);
    }
}
