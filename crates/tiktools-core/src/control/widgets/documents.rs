//! Local widget documents: template + behavior, validated and compiled by
//! `tiktools-widget-template` (vize + utilitycss) on every save.
//!
//! A document is the local working copy. Saving stores the source in app
//! state and, when the template compiles, writes the runtime artifacts
//! (`{id}.json` manifest, `{id}.js`, `{id}.css`) next to the served OBS
//! bundle, mirroring the old cloud-overlay document reference mechanism.
//! The cloud backend is only a backup store for these sources later; nothing
//! here talks to it.

use super::{WidgetsCopyResult, GATEWAY_LOOPBACK_V4, GATEWAY_PLUGIN_ID};
use crate::AppCore;
use serde_json::{json, Value};
use tiktools_toolchain_contract::WidgetDiagnostic;

use super::super::OperationError;

const INDEX_KEY: &str = "widgets.documents.index";
const SERVED_DIRS: [&str; 2] = ["dist/widgets/cloud-overlay", "widgets/cloud-overlay"];
const DEFAULT_KINDS: [&str; 8] = [
    "follow",
    "gift",
    "chat",
    "share",
    "subscribe",
    "likes",
    "ranking",
    "reveal",
];

fn doc_key(id: &str) -> String {
    format!("widgets.document.{id}")
}

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |duration| duration.as_secs())
}

fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
}

fn behavior_type(behavior: &Value) -> Option<&str> {
    behavior.get("type").and_then(Value::as_str)
}

fn check_number(behavior: &Value, key: &str, max: f64) -> Result<(), String> {
    match behavior.get(key).and_then(Value::as_f64) {
        Some(value) if value.is_finite() && (0.0..=max).contains(&value) => Ok(()),
        _ => Err(format!(
            "behavior.{key} must be a number between 0 and {max}"
        )),
    }
}

/// Structural behavior validation: closed types, closed keys, bounded numbers.
fn validate_behavior(behavior: &Value) -> Result<(), String> {
    let object = behavior.as_object().ok_or("behavior must be an object")?;
    let kind = behavior_type(behavior).ok_or("behavior.type is required")?;
    let allowed_keys: &[&str] = match kind {
        "alert" => &["type", "event", "visibleMs"],
        "gift-combo" => &["type", "visibleMs", "comboTimeoutMs", "minDiamonds"],
        "chat-list" | "leaderboard" => &["type", "limit"],
        "ranking" => &["type", "rankingId"],
        "reveal" => &["type", "rankingId", "competitionId"],
        _ => return Err(format!("unknown behavior type `{kind}`")),
    };
    if let Some(unknown) = object
        .keys()
        .find(|key| !allowed_keys.contains(&key.as_str()))
    {
        return Err(format!("unknown behavior key `{unknown}`"));
    }
    match kind {
        "alert" => {
            let event = behavior.get("event").and_then(Value::as_str).unwrap_or("");
            if !["follow", "share", "subscribe"].contains(&event) {
                return Err("behavior.event must be follow, share or subscribe".to_owned());
            }
            check_number(behavior, "visibleMs", 600_000.0)
        }
        "gift-combo" => {
            check_number(behavior, "visibleMs", 600_000.0)?;
            check_number(behavior, "comboTimeoutMs", 600_000.0)?;
            check_number(behavior, "minDiamonds", 1_000_000.0)
        }
        "chat-list" | "leaderboard" => match behavior.get("limit").and_then(Value::as_i64) {
            Some(limit) if (1..=500).contains(&limit) => Ok(()),
            _ => Err("behavior.limit must be an integer between 1 and 500".to_owned()),
        },
        "ranking" | "reveal" => {
            let ranking_id = behavior
                .get("rankingId")
                .and_then(Value::as_str)
                .unwrap_or("");
            if ranking_id.trim().is_empty() || ranking_id.len() > 128 {
                return Err("behavior.rankingId is required".to_owned());
            }
            Ok(())
        }
        _ => unreachable!("kind checked above"),
    }
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct WidgetDocumentSummary {
    pub id: String,
    pub title: String,
    pub behavior_type: String,
    /// True when the template carries a `<script setup>` block: the
    /// document opted into scripted mode. It backs up to the owner's
    /// private Cloud library like any other document (labeled
    /// `hasScript` everywhere) and previews through the gateway page
    /// instead of in-page.
    pub has_script: bool,
    pub updated_at: u64,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct WidgetDocument {
    pub id: String,
    pub title: String,
    pub behavior: Value,
    pub template: String,
    /// Compiled utility CSS from the last successful save (empty when the
    /// template does not compile or the stylesheet exceeds the stored cap).
    /// The editor preview renders with it; OBS always loads the artifact file.
    #[serde(default)]
    pub css: String,
    pub updated_at: u64,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct WidgetDocumentSaveResult {
    pub id: String,
    pub diagnostics: Vec<WidgetDiagnostic>,
    pub css: String,
    pub updated_at: u64,
}

/// Cap for the CSS persisted inside the document record (app-state values
/// are bounded); larger artifacts still ship as files for OBS.
const MAX_STORED_CSS_BYTES: usize = 16 * 1024;

fn stored_css(css: &str) -> String {
    if css.len() <= MAX_STORED_CSS_BYTES {
        css.to_owned()
    } else {
        String::new()
    }
}

impl AppCore {
    fn documents_index(&self) -> Result<Vec<String>, OperationError> {
        let state = self.app_state_get(Some(std::slice::from_ref(&INDEX_KEY.to_owned())))?;
        let ids = state
            .get(INDEX_KEY)
            .and_then(|raw| serde_json::from_str::<Vec<String>>(raw).ok())
            .unwrap_or_default();
        Ok(ids.into_iter().filter(|id| valid_id(id)).collect())
    }

    fn documents_write_index(&self, ids: &[String]) -> Result<(), OperationError> {
        let raw = serde_json::to_string(ids)
            .map_err(|error| OperationError::internal(error.to_string()))?;
        self.app_state_set(INDEX_KEY, &raw)?;
        Ok(())
    }

    fn load_document_raw(&self, id: &str) -> Result<Option<WidgetDocument>, OperationError> {
        if !valid_id(id) {
            return Err(OperationError::invalid("invalid widget document id"));
        }
        let key = doc_key(id);
        let state = self.app_state_get(Some(std::slice::from_ref(&key)))?;
        let Some(raw) = state.get(&key).filter(|raw| !raw.is_empty()) else {
            return Ok(None);
        };
        let document: WidgetDocument = serde_json::from_str(raw).map_err(|error| {
            OperationError::internal(format!("stored widget document is unreadable: {error}"))
        })?;
        Ok(Some(document))
    }

    fn seed_default_documents(&self) -> Result<(), OperationError> {
        let mut ids = Vec::new();
        for kind in DEFAULT_KINDS {
            let id = format!("default-{kind}");
            let behavior = tiktools_toolchain_contract::default_behavior(kind, "preview")
                .ok_or_else(|| OperationError::internal("missing default behavior"))?;
            let template = tiktools_toolchain_contract::default_template(kind)
                .ok_or_else(|| OperationError::internal("missing default template"))?;
            let title = match kind {
                "follow" => "Follow alert",
                "gift" => "Gift alert",
                "chat" => "Chat message",
                "share" => "Share alert",
                "subscribe" => "Subscribe alert",
                "likes" => "Top likes",
                "ranking" => "Ranking",
                _ => "Winner reveal",
            };
            let (_, css) = self.compile_and_write(&id, &behavior, template)?;
            self.persist_document(&WidgetDocument {
                id: id.clone(),
                title: title.to_owned(),
                behavior: behavior.clone(),
                template: template.to_owned(),
                css,
                updated_at: now_secs(),
            })?;
            ids.push(id);
        }
        self.documents_write_index(&ids)
    }

    fn persist_document(&self, document: &WidgetDocument) -> Result<(), OperationError> {
        let raw = serde_json::to_string(document)
            .map_err(|error| OperationError::internal(error.to_string()))?;
        self.app_state_set(&doc_key(&document.id), &raw)?;
        Ok(())
    }

    /// Compiles through the implementation selected for this build. Unit
    /// tests keep the cheap in-process compiler; application builds use the
    /// integrated process provider so vize and utilitycss stay out of the
    /// host binary.
    fn compile_widget_template(
        &self,
        template: &str,
        behavior: &Value,
        scope: &str,
    ) -> Result<tiktools_toolchain_contract::CompiledWidget, Vec<WidgetDiagnostic>> {
        #[cfg(test)]
        {
            tiktools_widget_template::compile_template(template, behavior, scope)
        }
        #[cfg(not(test))]
        {
            self.compile_widget_template_process(template, behavior, scope)
        }
    }

    #[cfg(not(test))]
    fn compile_widget_template_process(
        &self,
        template: &str,
        behavior: &Value,
        scope: &str,
    ) -> Result<tiktools_toolchain_contract::CompiledWidget, Vec<WidgetDiagnostic>> {
        use tiktools_toolchain_contract::{
            CompileWidgetRequest, CompileWidgetResponse, COMPILE_WIDGET_ACTION, TOOLCHAIN_PLUGIN_ID,
        };

        fn unavailable(error: impl std::fmt::Display) -> Vec<WidgetDiagnostic> {
            vec![WidgetDiagnostic::new(format!(
                "integrated widget toolchain unavailable: {error}"
            ))]
        }

        self.plugins
            .start_generation(TOOLCHAIN_PLUGIN_ID)
            .map_err(unavailable)?;
        let request = serde_json::to_value(CompileWidgetRequest {
            source: template.to_owned(),
            behavior: behavior.clone(),
            scope: scope.to_owned(),
        })
        .map_err(unavailable)?;
        let call = json!({
            "type": "action",
            "action": {
                "typeId": COMPILE_WIDGET_ACTION,
                "config": request,
            },
            "event": {},
        });
        let response = self
            .plugins
            .call_blocking_with_timeout(
                TOOLCHAIN_PLUGIN_ID,
                &call,
                std::time::Duration::from_secs(30),
            )
            .map_err(unavailable)?;
        let result = response.get("result").cloned().ok_or_else(|| {
            vec![WidgetDiagnostic::new(
                "integrated widget toolchain returned no structured result",
            )]
        })?;
        let response: CompileWidgetResponse =
            serde_json::from_value(result).map_err(unavailable)?;
        if let Some(compiled) = response.compiled {
            Ok(compiled)
        } else if response.diagnostics.is_empty() {
            Err(vec![WidgetDiagnostic::new(
                "integrated widget toolchain returned neither output nor diagnostics",
            )])
        } else {
            Err(response.diagnostics)
        }
    }

    /// Compiles the template and writes runtime artifacts next to the served
    /// bundle. Returns the diagnostics and the CSS to persist on the
    /// document (empty when invalid); artifacts are removed when invalid.
    fn compile_and_write(
        &self,
        id: &str,
        behavior: &Value,
        template: &str,
    ) -> Result<(Vec<WidgetDiagnostic>, String), OperationError> {
        let scope = format!("[data-widget-doc=\"{id}\"]");
        match self.compile_widget_template(template, behavior, &scope) {
            Ok(compiled) => {
                let css = stored_css(&compiled.css);
                if self.documents_dir().is_none() {
                    // The template compiles and previews, but OBS could
                    // never load it: surface that instead of silently
                    // skipping the artifacts (the old behavior hid a
                    // missing gateway bundle for weeks).
                    return Ok((
                        vec![WidgetDiagnostic {
                            message: "widget assets directory not available: reinstall or                                       repair the Event Gateway plugin bundle"
                                .to_owned(),
                            line: None,
                            column: None,
                        }],
                        css,
                    ));
                }
                self.write_artifact_files(id, behavior, &compiled)?;
                Ok((Vec::new(), css))
            }
            Err(diagnostics) => {
                self.remove_artifact_files(id);
                Ok((diagnostics, String::new()))
            }
        }
    }

    fn write_artifact_files(
        &self,
        id: &str,
        behavior: &Value,
        compiled: &tiktools_toolchain_contract::CompiledWidget,
    ) -> Result<(), OperationError> {
        let Some(directory) = self.documents_dir() else {
            return Ok(());
        };
        let manifest = json!({
            "id": id,
            "behavior": behavior,
            "js": format!("{id}.js"),
            "css": format!("{id}.css"),
        });
        write_atomic(&directory.join(format!("{id}.js")), compiled.js.as_bytes())?;
        write_atomic(
            &directory.join(format!("{id}.css")),
            compiled.css.as_bytes(),
        )?;
        write_atomic(
            &directory.join(format!("{id}.json")),
            serde_json::to_vec(&manifest)
                .map_err(|error| OperationError::internal(error.to_string()))?
                .as_slice(),
        )?;
        prune_documents(&directory);
        Ok(())
    }

    fn remove_artifact_files(&self, id: &str) {
        if let Some(directory) = self.documents_dir() {
            for extension in ["js", "css", "json"] {
                let _ = std::fs::remove_file(directory.join(format!("{id}.{extension}")));
            }
        }
    }

    fn documents_dir(&self) -> Option<std::path::PathBuf> {
        let plugin = self.require_discovered(GATEWAY_PLUGIN_ID).ok()?;
        SERVED_DIRS
            .iter()
            .map(|relative| plugin.directory.join(relative))
            .find(|path| path.is_dir())
            .map(|path| path.join("documents"))
    }

    pub fn widgets_documents_list(&self) -> Result<Vec<WidgetDocumentSummary>, OperationError> {
        let mut ids = self.documents_index()?;
        if ids.is_empty() {
            self.seed_default_documents()?;
            ids = self.documents_index()?;
        }
        let mut summaries = Vec::new();
        for id in ids {
            if let Some(document) = self.load_document_raw(&id)? {
                // Self-heal: restaging the gateway bundle replaces the
                // served directory and wipes documents/ artifacts while
                // app state keeps the sources — rewrite missing ones.
                if let Some(dir) = self.documents_dir() {
                    if !dir.join(format!("{}.js", document.id)).exists() {
                        let _ = self.compile_and_write(
                            &document.id,
                            &document.behavior,
                            &document.template,
                        );
                    }
                }
                summaries.push(WidgetDocumentSummary {
                    behavior_type: behavior_type(&document.behavior)
                        .unwrap_or_default()
                        .to_owned(),
                    has_script: tiktools_toolchain_contract::template_has_script(
                        &document.template,
                    ),
                    id: document.id,
                    title: document.title,
                    updated_at: document.updated_at,
                });
            }
        }
        Ok(summaries)
    }

    /// Creates a new local document from the built-in starter template of a
    /// kind (`follow`, `gift`, `chat`, `share`, `subscribe`, `likes`,
    /// `ranking`, `reveal`). The starter templates are the same files the
    /// documentation site publishes as defaults.
    pub fn widgets_documents_create(&self, kind: &str) -> Result<WidgetDocument, OperationError> {
        self.widgets_documents_create_with(kind, None)
    }

    pub fn widgets_documents_create_with(
        &self,
        kind: &str,
        ranking_id: Option<&str>,
    ) -> Result<WidgetDocument, OperationError> {
        if !DEFAULT_KINDS.contains(&kind) {
            return Err(OperationError::invalid("unknown widget kind"));
        }
        let behavior =
            tiktools_toolchain_contract::default_behavior(kind, ranking_id.unwrap_or("preview"))
                .ok_or_else(|| OperationError::internal("missing default behavior"))?;
        let template = tiktools_toolchain_contract::default_template(kind)
            .ok_or_else(|| OperationError::internal("missing default template"))?;
        let mut ids = self.documents_index()?;
        let mut id = String::new();
        while id.is_empty() || ids.contains(&id) {
            id = format!("doc-{}-{:08x}", now_secs() % 100_000, fastrand::u32(..));
        }
        let (_, css) = self.compile_and_write(&id, &behavior, template)?;
        let document = WidgetDocument {
            id: id.clone(),
            title: format!("{} widget", kind),
            behavior: behavior.clone(),
            template: template.to_owned(),
            css,
            updated_at: now_secs(),
        };
        self.persist_document(&document)?;
        ids.push(id.clone());
        self.documents_write_index(&ids)?;
        Ok(document)
    }

    /// Finds the ranking/reveal document for a ranking (creating it from
    /// the starter template on first use), so ranking pages can copy its
    /// OBS URL without stacking duplicate documents.
    pub fn widgets_documents_ensure(
        &self,
        kind: &str,
        ranking_id: &str,
        competition_id: Option<&str>,
    ) -> Result<WidgetDocument, OperationError> {
        if !matches!(kind, "ranking" | "reveal") {
            return Err(OperationError::invalid(
                "ensure only supports ranking documents",
            ));
        }
        if ranking_id.trim().is_empty() || ranking_id.len() > 128 {
            return Err(OperationError::invalid("rankingId is required"));
        }
        for summary in self.widgets_documents_list()? {
            let Some(document) = self.load_document_raw(&summary.id)? else {
                continue;
            };
            let behavior = &document.behavior;
            let same_kind = behavior_type(behavior) == Some(kind)
                || (kind == "ranking" && behavior_type(behavior) == Some("ranking"));
            let same_ranking =
                behavior.get("rankingId").and_then(Value::as_str) == Some(ranking_id);
            let same_competition = competition_id.is_none()
                || behavior.get("competitionId").and_then(Value::as_str) == competition_id
                || behavior.get("competitionId").is_none();
            if same_kind && same_ranking && same_competition {
                return Ok(document);
            }
        }
        let document = self.widgets_documents_create_with(kind, Some(ranking_id))?;
        if let Some(competition_id) = competition_id {
            let mut behavior = document.behavior.clone();
            if let Some(object) = behavior.as_object_mut() {
                object.insert("competitionId".to_owned(), Value::from(competition_id));
            }
            let (diagnostics, css) =
                self.compile_and_write(&document.id, &behavior, &document.template)?;
            if !diagnostics.is_empty() {
                return Err(OperationError::internal("starter template did not compile"));
            }
            let updated = WidgetDocument {
                behavior: behavior.clone(),
                css,
                ..document.clone()
            };
            self.persist_document(&updated)?;
            return Ok(updated);
        }
        Ok(document)
    }

    pub fn widgets_documents_get(&self, id: &str) -> Result<WidgetDocument, OperationError> {
        self.load_document_raw(id)?
            .ok_or_else(|| OperationError::not_found("widget document not found"))
    }

    pub fn widgets_documents_save(
        &self,
        id: Option<&str>,
        title: &str,
        behavior: &Value,
        template: &str,
    ) -> Result<WidgetDocumentSaveResult, OperationError> {
        let title = title.trim();
        if title.is_empty() || title.chars().count() > 120 {
            return Err(OperationError::invalid("title must be 1..=120 characters"));
        }
        validate_behavior(behavior).map_err(OperationError::invalid)?;
        let mut ids = self.documents_index()?;
        let id = match id {
            Some(id) if valid_id(id) => id.to_owned(),
            Some(_) => return Err(OperationError::invalid("invalid widget document id")),
            None => {
                let mut candidate = String::new();
                while candidate.is_empty() || ids.contains(&candidate) {
                    candidate = format!("doc-{}-{:08x}", now_secs() % 100_000, fastrand::u32(..));
                }
                candidate
            }
        };
        let updated_at = now_secs();
        let (diagnostics, css) = self.compile_and_write(&id, behavior, template)?;
        let document = WidgetDocument {
            id: id.clone(),
            title: title.to_owned(),
            behavior: behavior.clone(),
            template: template.to_owned(),
            css: css.clone(),
            updated_at,
        };
        self.persist_document(&document)?;
        if !ids.contains(&id) {
            ids.push(id.clone());
            self.documents_write_index(&ids)?;
        }
        Ok(WidgetDocumentSaveResult {
            id,
            diagnostics,
            css,
            updated_at,
        })
    }

    pub fn widgets_documents_delete(&self, id: &str) -> Result<(), OperationError> {
        if !valid_id(id) {
            return Err(OperationError::invalid("invalid widget document id"));
        }
        let mut ids = self.documents_index()?;
        ids.retain(|existing| existing != id);
        self.documents_write_index(&ids)?;
        // app_state has no delete; an empty value reads back as missing.
        self.app_state_set(&doc_key(id), "")?;
        self.remove_artifact_files(id);
        Ok(())
    }

    /// Copies the OBS Browser Source URL of one local widget document.
    pub fn widgets_copy_document_url(&self, id: &str) -> Result<WidgetsCopyResult, OperationError> {
        let document = self.widgets_documents_get(id)?;
        let (diagnostics, _) =
            self.compile_and_write(id, &document.behavior, &document.template)?;
        if let Some(first) = diagnostics.first() {
            return Err(OperationError::invalid(format!(
                "widget template has problems: {}",
                first.message
            )));
        }
        let plugin = self.require_discovered(GATEWAY_PLUGIN_ID)?;
        let values = self
            .capabilities
            .load_plugin_settings_raw(&plugin.manifest)
            .map_err(|error| OperationError::internal(error.to_string()))?;
        let port = self.gateway_port(&values);
        let bind = self.gateway_bind(&values);
        // No credential enters the URL: same-origin pages authenticate by
        // Origin at the gateway handshake, and the gateway scopes topics
        // to this document's behavior via the `doc` query parameter.
        if self.documents_dir().is_none() {
            return Err(OperationError::unavailable(
                "widget assets directory is not available; reinstall or repair the Event Gateway plugin, then retry",
            ));
        }
        let host = match bind {
            std::net::IpAddr::V4(_) => GATEWAY_LOOPBACK_V4.to_owned(),
            std::net::IpAddr::V6(addr) => format!("[{addr}]"),
        };
        let url = format!("http://{host}:{port}/widgets/cloud-overlay/#doc={id}");
        copy_text_to_clipboard(&url)?;
        tracing::debug!(
            widget_document = id,
            "widget document OBS URL copied to clipboard"
        );
        Ok(WidgetsCopyResult { ok: true })
    }
}

fn write_atomic(path: &std::path::Path, bytes: &[u8]) -> Result<(), OperationError> {
    use std::io::Write;
    let directory = path
        .parent()
        .ok_or_else(|| OperationError::internal("document path has no parent"))?;
    let internal = |error: std::io::Error| OperationError::internal(error.to_string());
    std::fs::create_dir_all(directory).map_err(internal)?;
    let temporary = directory.join(format!(".tmp-{}", fastrand::u32(..)));
    let mut file = std::fs::File::create(&temporary).map_err(internal)?;
    file.write_all(bytes).map_err(internal)?;
    file.flush().map_err(internal)?;
    drop(file);
    std::fs::rename(&temporary, path).map_err(internal)
}

/// Keeps the served documents directory bounded like the old reference store.
fn prune_documents(directory: &std::path::Path) {
    const KEEP: usize = 128;
    let Ok(entries) = std::fs::read_dir(directory) else {
        return;
    };
    let mut manifests: Vec<(std::time::SystemTime, String)> = entries
        .filter_map(|entry| {
            let entry = entry.ok()?;
            let path = entry.path();
            if path.extension().and_then(|value| value.to_str()) != Some("json") {
                return None;
            }
            let stem = path.file_stem()?.to_str()?.to_owned();
            let modified = entry.metadata().ok()?.modified().ok()?;
            Some((modified, stem))
        })
        .collect();
    manifests.sort_by_key(|(modified, _)| std::cmp::Reverse(*modified));
    for (_, stem) in manifests.into_iter().skip(KEEP) {
        for extension in ["js", "css", "json"] {
            let _ = std::fs::remove_file(directory.join(format!("{stem}.{extension}")));
        }
    }
}

#[cfg(not(target_os = "android"))]
fn copy_text_to_clipboard(text: &str) -> Result<(), OperationError> {
    use std::sync::{Mutex, OnceLock};
    // Keep one Clipboard alive for the process lifetime: on X11 the
    // selection is owned by the process that set it, so dropping the
    // handle right after writing loses the contents within ~100ms
    // (arboard warns and paste managers may never see the text).
    static CLIPBOARD: OnceLock<Mutex<Option<arboard::Clipboard>>> = OnceLock::new();
    let slot = CLIPBOARD.get_or_init(|| Mutex::new(None));
    let mut guard = slot.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if guard.is_none() {
        *guard = arboard::Clipboard::new().ok();
    }
    let clipboard = guard
        .as_mut()
        .ok_or_else(|| OperationError::unavailable("could not access the OS clipboard"))?;
    clipboard
        .set_text(text)
        .map_err(|_| OperationError::unavailable("could not access the OS clipboard"))
}

#[cfg(target_os = "android")]
fn copy_text_to_clipboard(_text: &str) -> Result<(), OperationError> {
    Err(OperationError::capability_unavailable(
        "OS clipboard has no Android backend",
    ))
}
