use super::{AppCore, Arc, HostMessage, PageMessage, Value};
#[cfg(feature = "native-tiktok")]
use super::clean_unique_id;

use tiktools_plugin_api::MediaPickerOptions;

impl AppCore {
    /// Routes one page message to the handler of its feature area.
    pub async fn handle_page_message(self: &Arc<Self>, message: PageMessage) {
        match message {
            PageMessage::Disconnect => self.handle_disconnect().await,
            PageMessage::Connect {
                unique_id,
                session_cookie,
                room_id,
            } => {
                self.handle_connect(unique_id, session_cookie, room_id)
                    .await
            }
            PageMessage::PickLive { session_cookie } => self.handle_pick_live(session_cookie).await,
            PageMessage::OpenMediaPicker {
                request_id,
                mode,
                kind,
                title,
                initial_directory,
                extensions,
            } => {
                let options = MediaPickerOptions {
                    mode,
                    kind,
                    title,
                    initial_directory,
                    extensions,
                };
                self.handle_open_media_picker(request_id, options).await;
            }
            PageMessage::GetPointsConfig => self.handle_get_points_config(),
            PageMessage::UpdatePointsConfig { config } => self.handle_update_points_config(config),
            PageMessage::GetLeaderboard { limit } => self.handle_get_leaderboard(limit),
            PageMessage::ResetPoints { unique_id } => self.handle_reset_points(unique_id),
            PageMessage::AdjustPoints { unique_id, delta } => {
                self.handle_adjust_points(unique_id, delta);
            }
            PageMessage::GetCreator { unique_id } => self.handle_get_creator(unique_id),
            PageMessage::GetRecentCreators { limit } => self.handle_get_recent_creators(limit),
            PageMessage::GetAppState { keys } => self.handle_get_app_state(keys),
            PageMessage::SetAppState { key, value } => self.handle_set_app_state(key, value),
            PageMessage::ClearCreatorHistory => self.handle_clear_creator_history(),
            PageMessage::DebugGift { gift_id } => self.handle_debug_gift(gift_id),
            PageMessage::GetAutomationWorkflows => self.emit_persisted_workflows(),
            PageMessage::GetAutomationNodes => self.handle_get_automation_nodes(),
            PageMessage::GetAutomationContext => self.handle_get_automation_context(),
            PageMessage::SaveAutomationWorkflow { graph } => {
                self.handle_save_automation_workflow(graph);
            }
            PageMessage::DeleteAutomationWorkflow { id } => {
                self.handle_delete_automation_workflow(id);
            }
            PageMessage::SetAutomationWorkflowEnabled { id, enabled } => {
                self.handle_set_automation_workflow_enabled(id, enabled);
            }
            PageMessage::GetGiftCatalog => self.emit_persisted_gifts(),
            PageMessage::GetBehavior => self.handle_get_behavior(),
            PageMessage::SaveAction { action } => {
                self.save_behavior_record("behavior_actions", action);
            }
            PageMessage::DeleteAction { id } => {
                self.delete_behavior_record("behavior_actions", &id);
            }
            PageMessage::SetActionEnabled { id, enabled } => {
                self.set_behavior_enabled("behavior_actions", &id, enabled);
            }
            PageMessage::SaveEvent { event } => {
                self.save_behavior_record("behavior_events", event);
            }
            PageMessage::DeleteEvent { id } => {
                self.delete_behavior_record("behavior_events", &id);
            }
            PageMessage::SetEventEnabled { id, enabled } => {
                self.set_behavior_enabled("behavior_events", &id, enabled);
            }
            PageMessage::SetPluginInstall { id, installed } => {
                self.handle_set_plugin_install(id, installed);
            }
            PageMessage::SetPluginEnabled { id, enabled } => {
                self.handle_set_plugin_enabled(id, enabled);
            }
            PageMessage::InstallPluginPackage {
                path,
                replace_existing,
            } => {
                self.handle_install_plugin_package(path, replace_existing);
            }
            PageMessage::UninstallPluginPackage { id } => {
                self.handle_uninstall_plugin_package(id);
            }
            PageMessage::GetActionOptions {
                source,
                refresh,
                context,
            } => {
                self.handle_get_action_options(source, refresh, context)
                    .await;
            }
            PageMessage::ExecutePluginAction {
                action_type,
                config,
            } => {
                self.execute_plugin_action_ipc(action_type, config).await;
            }
            PageMessage::TestPluginConnection { id } => {
                self.probe_plugin_connection(&id).await;
            }
            PageMessage::ProvisionPluginToken {
                id,
                username,
                password,
            } => {
                self.provision_plugin_token(id, username, password).await;
            }
            PageMessage::GetPluginSettings { id } => {
                self.emit_plugin_settings(&id);
            }
            PageMessage::SavePluginSettings { id, values } => {
                self.save_plugin_settings(&id, values);
            }
            PageMessage::AnalyzeAutomationScript {
                node_id,
                source,
                offset,
                event_type,
            } => {
                self.handle_analyze_automation_script(node_id, source, offset, event_type);
            }
            PageMessage::TestAction { action, trigger } => {
                self.handle_test_action(action, trigger).await;
            }
            PageMessage::TestEvent { event } => self.handle_test_event(event).await,
            PageMessage::TestProcessor {
                plugin_id,
                processor_id,
                event,
            } => {
                self.handle_test_processor(plugin_id, processor_id, event)
                    .await;
            }
            PageMessage::GetProcessorStatus => self.handle_get_processor_status(),
            PageMessage::GetAnalyticsSummary {
                creator_unique_id,
                start_day,
                end_day,
                limit,
            } => {
                self.handle_get_analytics_summary(creator_unique_id, start_day, end_day, limit);
            }
        }
    }

    // Live connection

    async fn handle_disconnect(self: &Arc<Self>) {
        self.live_disconnect().await;
        self.emit(HostMessage::connection_disconnected());
    }

    async fn handle_connect(
        self: &Arc<Self>,
        unique_id: String,
        session_cookie: String,
        room_id: Option<String>,
    ) {
        #[cfg(feature = "native-tiktok")]
        let display_id = clean_unique_id(&unique_id);
        #[cfg(not(feature = "native-tiktok"))]
        let display_id = {
            let trimmed = unique_id.trim().trim_start_matches('@');
            (!trimmed.is_empty()).then(|| trimmed.to_owned())
        };
        self.emit(HostMessage::Connection {
            status: crate::ipc::messages::ConnectionStatus::Connecting,
            unique_id: display_id,
            title: None,
            room_id: room_id.clone(),
            avatar_url: None,
        });
        if let Err(error) = self.live_connect(unique_id, session_cookie, room_id).await {
            self.emit(HostMessage::Error {
                phase: crate::ipc::messages::ErrorPhase::Connect,
                message: error.message().to_owned(),
            });
            self.emit(HostMessage::connection_disconnected());
        }
    }

    async fn handle_pick_live(self: &Arc<Self>, session_cookie: String) {
        if let Err(error) = self.live_pick(session_cookie).await {
            self.emit(HostMessage::Error {
                phase: crate::ipc::messages::ErrorPhase::Connect,
                message: error.message().to_owned(),
            });
            self.emit(HostMessage::connection_disconnected());
        }
    }

    async fn handle_open_media_picker(
        self: &Arc<Self>,
        request_id: String,
        options: MediaPickerOptions,
    ) {
        let (selection, error) = match self.open_media_picker(options).await {
            Ok(selection) => (selection, None),
            Err(error) => (None, Some(error.to_string())),
        };
        self.emit(HostMessage::MediaSelected {
            request_id,
            selection,
            error,
        });
    }

    // Points, creators and app state

    fn handle_get_points_config(&self) {
        self.emit(HostMessage::PointsConfig {
            config: self.points_config(),
        });
    }

    fn handle_update_points_config(&self, config: crate::ipc::messages::PartialPointsConfig) {
        self.emit(HostMessage::PointsConfig {
            config: self.points_update_config(config),
        });
    }

    fn handle_get_leaderboard(&self, limit: Option<i64>) {
        self.emit(HostMessage::Leaderboard {
            viewers: self.points_leaderboard(limit),
        });
    }

    fn handle_reset_points(&self, unique_id: Option<String>) {
        self.points_reset(unique_id.as_deref());
        self.emit(HostMessage::Leaderboard {
            viewers: self.points_leaderboard(Some(100)),
        });
    }

    fn handle_adjust_points(&self, unique_id: String, delta: f64) {
        if let Ok(award) = self.points_adjust(&unique_id, delta) {
            self.emit(HostMessage::PointsAwarded {
                unique_id: award.unique_id,
                delta: award.delta,
                total_points: award.total_points,
                level: award.level,
            });
        }
        self.emit(HostMessage::Leaderboard {
            viewers: self.points_leaderboard(Some(100)),
        });
    }

    fn handle_get_creator(&self, unique_id: Option<String>) {
        self.emit(HostMessage::CreatorState {
            creator: self.creator_get(unique_id.as_deref()),
        });
    }

    fn handle_get_recent_creators(&self, limit: Option<i64>) {
        self.emit(HostMessage::RecentCreators {
            creators: self.creator_recent(limit),
        });
    }

    fn handle_get_app_state(&self, keys: Option<Vec<String>>) {
        self.emit(HostMessage::AppState {
            state: self.app_state_get(keys.as_deref()).unwrap_or_default(),
        });
    }

    fn handle_set_app_state(&self, key: String, value: String) {
        match self.app_state_set(&key, &value) {
            Ok(state) => self.emit(HostMessage::AppState { state }),
            Err(error) => self.emit(HostMessage::BehaviorError {
                message: error.message().to_owned(),
            }),
        }
    }

    fn handle_clear_creator_history(&self) {
        self.creator_history_clear();
        self.emit(HostMessage::RecentCreators {
            creators: Vec::new(),
        });
        self.emit(HostMessage::CreatorState { creator: None });
    }

    fn handle_debug_gift(&self, gift_id: Option<String>) {
        let debug = self.gift_debug(gift_id.as_deref());
        self.emit(HostMessage::GiftDebug {
            gift_id: debug.gift_id,
            icon_url: debug.icon_url,
            has_icon: debug.has_icon,
            total_gifts: debug.total_gifts,
        });
    }

    // Automation workflows

    fn handle_get_automation_nodes(&self) {
        self.emit(HostMessage::AutomationNodeCatalog {
            nodes: self.automation_nodes(),
        });
    }

    fn handle_get_automation_context(&self) {
        let (event, captured_at) = self.automation_context();
        self.emit(HostMessage::AutomationContext { event, captured_at });
    }

    fn handle_save_automation_workflow(&self, graph: Value) {
        match self.workflow_save(graph) {
            Ok(_) => self.emit_persisted_workflows(),
            Err(error) => self.emit(HostMessage::AutomationError {
                message: error.message().to_owned(),
            }),
        }
    }

    fn handle_delete_automation_workflow(&self, id: String) {
        #[cfg(feature = "persistence")]
        if let Err(error) = self.workflow_delete(&id) {
            self.emit(HostMessage::AutomationError {
                message: error.message().to_owned(),
            });
        }
        #[cfg(not(feature = "persistence"))]
        let _ = id;
        self.emit_persisted_workflows();
    }

    fn handle_set_automation_workflow_enabled(&self, id: String, enabled: bool) {
        if let Err(error) = self.workflow_set_enabled(&id, enabled) {
            self.emit(HostMessage::AutomationError {
                message: error.message().to_owned(),
            });
        }
        self.emit_persisted_workflows();
    }

    fn handle_analyze_automation_script(
        &self,
        node_id: String,
        source: String,
        offset: u64,
        event_type: Option<String>,
    ) {
        match self.automation_script_analyze(&node_id, &source, offset, event_type.as_deref()) {
            Ok(analysis) => match serde_json::to_value(analysis) {
                Ok(analysis) => self.emit(HostMessage::AutomationScriptAnalysis { analysis }),
                Err(error) => self.emit(HostMessage::AutomationError {
                    message: error.to_string(),
                }),
            },
            Err(error) => self.emit(HostMessage::AutomationError {
                message: error.message().to_owned(),
            }),
        }
    }

    // Behavior records, plugins and processors

    fn handle_get_behavior(&self) {
        self.emit_persisted_behavior();
        self.emit(HostMessage::BehaviorRuns {
            runs: self.automation_runs(),
        });
    }

    fn handle_set_plugin_install(&self, id: String, installed: bool) {
        if let Err(error) = self.plugin_set_installed(&id, installed) {
            self.emit(HostMessage::AutomationError {
                message: error.message().to_owned(),
            });
        }
        self.emit_persisted_behavior();
    }

    fn handle_set_plugin_enabled(&self, id: String, enabled: bool) {
        if let Err(error) = self.plugin_set_enabled(&id, enabled) {
            self.emit(HostMessage::BehaviorError {
                message: error.message().to_owned(),
            });
        }
        self.emit_persisted_behavior();
    }

    async fn handle_get_action_options(
        self: &Arc<Self>,
        source: String,
        refresh: bool,
        context: Option<crate::ipc::messages::JsonObject>,
    ) {
        let context =
            context.map(|map| Value::Object(map.into_iter().collect::<serde_json::Map<_, _>>()));
        match self
            .plugin_action_options(&source, refresh, context.as_ref())
            .await
        {
            Ok((options, selected)) => self.emit(HostMessage::ActionOptions {
                source,
                options,
                selected,
                error: None,
            }),
            Err(error) => self.emit(HostMessage::ActionOptions {
                source,
                options: Vec::new(),
                selected: None,
                error: Some(error.message().to_owned()),
            }),
        }
    }

    async fn handle_test_action(self: &Arc<Self>, action: Value, trigger: Option<String>) {
        self.emit(HostMessage::BehaviorTestResult {
            runs: vec![
                self.test_automation_action(&action, trigger.as_deref())
                    .await,
            ],
        });
    }

    async fn handle_test_event(self: &Arc<Self>, event: Value) {
        self.emit(HostMessage::BehaviorTestResult {
            runs: vec![self.test_automation_event(&event, None).await],
        });
    }

    async fn handle_test_processor(
        self: &Arc<Self>,
        plugin_id: String,
        processor_id: String,
        event: Value,
    ) {
        match self.processor_test(&plugin_id, &processor_id, event).await {
            Ok(outcome) => self.emit(HostMessage::ProcessorTestResult {
                plugin_id: outcome.plugin_id,
                processor_id: outcome.processor_id,
                ok: outcome.ok,
                duration_ms: outcome.duration_ms,
                result: outcome.result,
                error: outcome.error,
            }),
            Err(error) => self.emit(HostMessage::ProcessorTestResult {
                plugin_id,
                processor_id,
                ok: false,
                duration_ms: 0,
                result: Value::Null,
                error: Some(error.message().to_owned()),
            }),
        }
    }

    fn handle_get_processor_status(&self) {
        self.emit(HostMessage::ProcessorStatus {
            processors: self.processor_status(),
        });
    }

    // Analytics

    fn handle_get_analytics_summary(
        &self,
        creator_unique_id: Option<String>,
        start_day: Option<i64>,
        end_day: Option<i64>,
        limit: Option<i64>,
    ) {
        if let Some(summary) =
            self.analytics_summary(creator_unique_id, start_day, end_day, limit, None)
        {
            self.emit(HostMessage::AnalyticsSummary { summary });
        }
    }

    fn handle_install_plugin_package(&self, path: String, replace_existing: bool) {
        // The installer owns canonicalization, validation, staging, and
        // atomic replacement. The frontend never supplies a plugin id or
        // destination: identity always comes from `plugin.json`.
        match self.plugin_install(&path, replace_existing) {
            Ok(installed) => {
                self.emit_persisted_behavior();
                self.emit(HostMessage::plugin_install_success(
                    installed.id,
                    installed.version,
                    replace_existing,
                ));
            }
            Err(error) => {
                let code = crate::ipc::messages::PluginInstallErrorCode::from_install_code(
                    error
                        .data
                        .as_ref()
                        .and_then(|data| data.get("code"))
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or_default(),
                );
                let message = error.message().to_owned();
                tracing::warn!(%message, ?code, "plugin package installation failed");
                self.emit(HostMessage::plugin_install_failure(code, message));
            }
        }
    }

    fn handle_uninstall_plugin_package(&self, id: String) {
        match self.plugin_uninstall(&id, false) {
            Ok(()) => {
                self.emit_persisted_behavior();
                self.emit(HostMessage::plugin_uninstall_success(id));
            }
            Err(error) => {
                let message = error.message().to_owned();
                tracing::warn!(plugin = %id, %message, "plugin package uninstall failed");
                self.emit(HostMessage::plugin_uninstall_failure(id, message));
            }
        }
    }

    /// Real (non-dry-run) plugin action execution for host-owned surfaces
    /// such as the TTS voice tester, automatic chat TTS, and the TTS audio
    /// output selector.
    ///
    /// Unlike `test-action`, this sends the declarative HTTP request. Input
    /// was already shape-validated by `PageMessage::parse`; actions whose
    /// descriptor declares a `text` field additionally require non-empty
    /// bounded spoken text, while textless actions (output switching) run
    /// with the given config. Every path emits a bounded
    /// `plugin-action-result`.
    async fn execute_plugin_action_ipc(
        self: &Arc<Self>,
        action_type: String,
        config: crate::ipc::messages::JsonObject,
    ) {
        let started = crate::helpers::now_millis();
        let needs_text = self.action_declares_field(&action_type, "text");
        let text = config
            .get("text")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_owned();
        if needs_text && text.trim().is_empty() {
            let duration_ms = crate::helpers::now_millis().saturating_sub(started);
            let message = "Give the voice tester some text to speak.".to_owned();
            self.emit(HostMessage::PluginActionResult {
                action_type,
                ok: false,
                summary: message.clone(),
                logs: Vec::new(),
                duration_ms,
                error: Some(message),
            });
            return;
        }
        if needs_text && text.len() > 4_096 {
            let duration_ms = crate::helpers::now_millis().saturating_sub(started);
            let message = "Text is too long (4,096 character limit).".to_owned();
            self.emit(HostMessage::PluginActionResult {
                action_type,
                ok: false,
                summary: message.clone(),
                logs: Vec::new(),
                duration_ms,
                error: Some(message),
            });
            return;
        }
        // Same authoritative execution as the control API; the pre-checks
        // above only preserve the voice-tester-specific UX messages.
        match self.plugin_action_execute(&action_type, config, true).await {
            Ok(outcome) => self.emit(HostMessage::PluginActionResult {
                action_type: outcome.action_type,
                ok: outcome.ok,
                summary: outcome.summary,
                logs: outcome.logs,
                duration_ms: outcome.duration_ms,
                error: outcome.error,
            }),
            Err(error) => {
                let duration_ms = crate::helpers::now_millis().saturating_sub(started);
                let message = error.message().to_owned();
                self.emit(HostMessage::PluginActionResult {
                    action_type,
                    ok: false,
                    summary: message.clone(),
                    logs: Vec::new(),
                    duration_ms,
                    error: Some(message),
                });
            }
        }
    }
}
