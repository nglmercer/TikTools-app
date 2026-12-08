//! Host-only OBS URL construction and clipboard writes.
use super::{
    portable_design, ObsRankingDisplay, OperationError, WidgetsCopyResult, GATEWAY_LOOPBACK_V4,
    GATEWAY_PLUGIN_ID, VALID_WIDGETS,
};
use crate::AppCore;

impl AppCore {
    /// Builds the OBS Browser Source URL and copies it to the OS clipboard.
    /// Only `{ok: true}` (or a typed, secret-free error) returns: the token
    /// never crosses into the caller. Copying needs a stored credential but
    /// deliberately not a running gateway — the URL stays valid, so OBS can
    /// hold it while the gateway (re)starts.
    pub fn widgets_copy_obs_url(&self, widget: &str) -> Result<WidgetsCopyResult, OperationError> {
        self.widgets_copy_obs_url_with_ranking(widget, None, None)
    }

    pub fn widgets_copy_obs_url_with_ranking(
        &self,
        widget: &str,
        ranking_id: Option<&str>,
        visualization: Option<&str>,
    ) -> Result<WidgetsCopyResult, OperationError> {
        self.widgets_copy_obs_url_with_display(
            widget,
            ranking_id,
            visualization,
            ObsRankingDisplay::default(),
        )
    }

    pub fn widgets_copy_obs_url_with_display(
        &self,
        widget: &str,
        ranking_id: Option<&str>,
        visualization: Option<&str>,
        display: ObsRankingDisplay,
    ) -> Result<WidgetsCopyResult, OperationError> {
        self.widgets_copy_obs_url_with_competition(widget, ranking_id, visualization, display, None)
    }

    pub fn widgets_copy_obs_url_with_competition(
        &self,
        widget: &str,
        ranking_id: Option<&str>,
        visualization: Option<&str>,
        display: ObsRankingDisplay,
        competition_id: Option<&str>,
    ) -> Result<WidgetsCopyResult, OperationError> {
        let ObsRankingDisplay {
            show_labels,
            show_percentages,
            show_legend,
        } = display;
        if let Some(competition_id) = competition_id {
            if widget != "ranking"
                || visualization != Some("roulette")
                || self.competition_get(competition_id)?.ranking_id
                    != ranking_id.unwrap_or_default()
            {
                return Err(OperationError::invalid(
                    "competition must match the roulette ranking",
                ));
            }
        }
        if widget == "ranking" {
            let id = ranking_id
                .filter(|id| !id.is_empty())
                .ok_or_else(|| OperationError::invalid("rankingId is required"))?;
            self.ranking_get(id)?;
            if visualization.is_some_and(|value| {
                !["ranking", "bar", "pie", "donut", "poll", "roulette"].contains(&value)
            }) {
                return Err(OperationError::invalid("invalid ranking visualization"));
            }
        } else if ranking_id.is_some()
            || visualization.is_some()
            || show_labels.is_some()
            || show_percentages.is_some()
            || show_legend.is_some()
        {
            return Err(OperationError::invalid(
                "ranking options require ranking widget",
            ));
        }
        if !VALID_WIDGETS.contains(&widget) {
            return Err(OperationError::invalid(
                "widget must be one of: follow, gift, chat, share, subscribe, likes, ranking",
            ));
        }
        let plugin = self.require_discovered(GATEWAY_PLUGIN_ID)?;
        let values = self
            .capabilities
            .load_plugin_settings_raw(&plugin.manifest)
            .map_err(|error| OperationError::internal(error.to_string()))?;
        let port = self.gateway_port(&values);
        let bind = self.gateway_bind(&values);
        let Some(credential) = self.gateway_widget_credential(&values) else {
            return Err(OperationError::unavailable(
                "no widget credential is stored; start the Event Gateway once, then retry",
            ));
        };
        let host = match bind {
            std::net::IpAddr::V4(_) => GATEWAY_LOOPBACK_V4.to_owned(),
            std::net::IpAddr::V6(addr) => format!("[{addr}]"),
        };
        let query = if widget == "ranking" {
            let mut serializer = url::form_urlencoded::Serializer::new(String::new());
            serializer.append_pair("rankingId", ranking_id.expect("validated ranking"));
            if let Some(visualization) = visualization {
                serializer.append_pair("visualization", visualization);
            }
            if let Some(competition_id) = competition_id {
                serializer.append_pair("competitionId", competition_id);
            }
            for (name, value) in [
                ("showLabels", show_labels),
                ("showPercentages", show_percentages),
                ("showLegend", show_legend),
            ] {
                if let Some(value) = value {
                    serializer.append_pair(name, if value { "true" } else { "false" });
                }
            }
            format!("?{}", serializer.finish())
        } else {
            String::new()
        };
        let mut url = format!(
            "http://{host}:{port}/widgets/{widget}/{query}#token={}",
            percent_encode_fragment(&credential)
        );
        let key = format!("widgets.design.{widget}");
        let state = self.app_state_get(Some(std::slice::from_ref(&key)))?;
        if let Some(design) = state.get(&key).and_then(|raw| portable_design(raw)) {
            url.push_str("&design=");
            url.push_str(&percent_encode_fragment(&design));
        }
        copy_text_to_clipboard(&url)?;
        tracing::debug!(widget, "widgets OBS URL copied to clipboard");
        Ok(WidgetsCopyResult { ok: true })
    }

    /// Copies the OBS URL of a cloud overlay. The host writes the document next to the
    /// served widget and the fragment carries only its reference, so a design is no
    /// longer bounded by the 6k URL limit; when no served directory is writable the
    /// document is embedded in the fragment as before.
    pub fn widgets_copy_cloud_overlay_url(
        &self,
        overlay: &str,
        id: &str,
    ) -> Result<WidgetsCopyResult, OperationError> {
        const MAX_PAYLOAD: usize = 96_000;
        const MAX_EMBEDDED: usize = 6000;
        if overlay.is_empty()
            || overlay.len() > MAX_PAYLOAD
            || !overlay
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
        {
            return Err(OperationError::invalid(
                "the overlay is not a valid OBS payload",
            ));
        }
        if id.is_empty()
            || id.len() > 64
            || !id
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
        {
            return Err(OperationError::invalid(
                "the overlay reference is not valid",
            ));
        }
        let plugin = self.require_discovered(GATEWAY_PLUGIN_ID)?;
        let values = self
            .capabilities
            .load_plugin_settings_raw(&plugin.manifest)
            .map_err(|error| OperationError::internal(error.to_string()))?;
        let port = self.gateway_port(&values);
        let bind = self.gateway_bind(&values);
        let Some(credential) = self.gateway_widget_credential(&values) else {
            return Err(OperationError::unavailable(
                "no widget credential is stored; start the Event Gateway once, then retry",
            ));
        };
        let host = match bind {
            std::net::IpAddr::V4(_) => GATEWAY_LOOPBACK_V4.to_owned(),
            std::net::IpAddr::V6(addr) => format!("[{addr}]"),
        };
        let mut url = format!(
            "http://{host}:{port}/widgets/cloud-overlay/#token={}",
            percent_encode_fragment(&credential)
        );
        if store_cloud_overlay_document(&plugin.directory, id, overlay) {
            url.push_str("&overlayDoc=");
            url.push_str(id);
        } else {
            if overlay.len() > MAX_EMBEDDED {
                return Err(OperationError::invalid(
                    "the overlay does not fit an OBS URL; remove elements and try again",
                ));
            }
            url.push_str("&overlay=");
            url.push_str(overlay);
        }
        copy_text_to_clipboard(&url)?;
        tracing::debug!("cloud overlay OBS URL copied to clipboard");
        Ok(WidgetsCopyResult { ok: true })
    }
}

/// Writes the decoded overlay next to the served widget so the OBS URL can carry only
/// `overlayDoc=<id>`. Returns false when no writable served directory exists: the
/// caller then falls back to the embedded fragment.
fn store_cloud_overlay_document(plugin: &std::path::Path, id: &str, overlay: &str) -> bool {
    use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
    let Ok(bytes) = URL_SAFE_NO_PAD.decode(overlay) else {
        return false;
    };
    let Ok(value) = serde_json::from_slice::<serde_json::Value>(&bytes) else {
        return false;
    };
    let Some(directory) = ["dist/widgets/cloud-overlay", "widgets/cloud-overlay"]
        .iter()
        .map(|relative| plugin.join(relative))
        .find(|path| path.is_dir())
        .map(|path| path.join("documents"))
    else {
        return false;
    };
    let Ok(body) = serde_json::to_vec(&value) else {
        return false;
    };
    if std::fs::create_dir_all(&directory).is_err() {
        return false;
    }
    let path = directory.join(format!("{id}.json"));
    let temporary = directory.join(format!(".{id}.tmp"));
    if std::fs::write(&temporary, body).is_err() {
        return false;
    }
    if std::fs::rename(&temporary, &path).is_err() {
        let _ = std::fs::remove_file(&temporary);
        return false;
    }
    prune_cloud_overlay_documents(&directory);
    true
}

/// Keeps the reference directory bounded: the newest documents stay, older OBS
/// sources past the limit stop resolving rather than filling the disk forever.
fn prune_cloud_overlay_documents(directory: &std::path::Path) {
    const KEEP: usize = 64;
    let Ok(entries) = std::fs::read_dir(directory) else {
        return;
    };
    let mut files: Vec<(std::time::SystemTime, std::path::PathBuf)> = entries
        .filter_map(|entry| {
            let entry = entry.ok()?;
            let path = entry.path();
            if path.extension().and_then(|value| value.to_str()) != Some("json") {
                return None;
            }
            let modified = entry.metadata().ok()?.modified().ok()?;
            Some((modified, path))
        })
        .collect();
    files.sort_by_key(|left| std::cmp::Reverse(left.0));
    for (_, path) in files.into_iter().skip(KEEP) {
        let _ = std::fs::remove_file(path);
    }
}

/// Fragment-encodes a credential the same way browsers do for `#token=…`
/// (unreserved marks stay literal, everything else becomes `%XX`).
pub(super) fn percent_encode_fragment(value: &str) -> String {
    const UNRESERVED: &[u8] =
        b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_.!~*'()";
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut encoded = String::with_capacity(value.len());
    for byte in value.as_bytes() {
        if UNRESERVED.contains(byte) {
            encoded.push(*byte as char);
        } else {
            encoded.push('%');
            encoded.push(HEX[(byte >> 4) as usize] as char);
            encoded.push(HEX[(byte & 15) as usize] as char);
        }
    }
    encoded
}

#[cfg(not(target_os = "android"))]
fn copy_text_to_clipboard(text: &str) -> Result<(), OperationError> {
    arboard::Clipboard::new()
        .and_then(|mut clipboard| clipboard.set_text(text))
        .map_err(|_| OperationError::unavailable("could not access the OS clipboard"))
}

#[cfg(target_os = "android")]
fn copy_text_to_clipboard(_text: &str) -> Result<(), OperationError> {
    Err(OperationError::capability_unavailable(
        "OS clipboard has no Android backend",
    ))
}

#[cfg(test)]
mod tests {
    use super::store_cloud_overlay_document;
    use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};

    fn scratch_dir(name: &str) -> std::path::PathBuf {
        let directory =
            std::env::temp_dir().join(format!("tiktools-obs-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir_all(&directory).unwrap();
        directory
    }

    #[test]
    fn document_reference_is_written_next_to_the_served_widget() {
        let root = scratch_dir("written");
        let widget = root.join("dist/widgets/cloud-overlay");
        std::fs::create_dir_all(&widget).unwrap();
        let payload = URL_SAFE_NO_PAD.encode(br#"{"overlayVersion":1}"#);
        assert!(store_cloud_overlay_document(&root, "draft-r0", &payload));
        let written = std::fs::read(widget.join("documents/draft-r0.json")).unwrap();
        assert_eq!(written, br#"{"overlayVersion":1}"#);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn document_reference_falls_back_without_a_served_widget_directory() {
        let root = scratch_dir("missing");
        let payload = URL_SAFE_NO_PAD.encode(br#"{"overlayVersion":1}"#);
        assert!(!store_cloud_overlay_document(&root, "draft-r0", &payload));
        let _ = std::fs::remove_dir_all(root);
    }
}
