use super::*;
use crate::AppCore;
use serde_json::Value;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use tiktools_plugin_loader::{PluginManager, PluginRoot, PluginSource};

struct NullEmitter;

impl crate::HostEmitter for NullEmitter {
    fn emit(&self, _message: crate::HostMessage) {}
}

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn temp_root(label: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!(
        "tiktools-widgets-test-{label}-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::SeqCst)
    ))
}

fn gateway_manifest() -> String {
    r#"{"schemaVersion": 3, "id": "tiktools.event-gateway", "name": "Event Gateway", "version": "1.0.0", "runtime": "declarative", "capabilities": [], "permissions": []}"#.to_owned()
}

/// AppCore with a discovered (but never running) gateway plugin and a
/// temp-rooted capability broker. The caller writes settings files
/// under `<root>/tiktools.event-gateway/settings.json`.
fn core_with_gateway() -> (AppCore, std::path::PathBuf) {
    let root = temp_root("core");
    let package = root.join("packages").join("gateway");
    std::fs::create_dir_all(&package).expect("test plugin dir");
    std::fs::write(package.join("plugin.json"), gateway_manifest()).expect("manifest");
    let manager = PluginManager::new(vec![PluginRoot {
        path: root.join("packages"),
        source: PluginSource::Development,
    }]);
    manager.scan().expect("test scan");
    assert!(manager.get(GATEWAY_PLUGIN_ID).is_some());
    let mut core = AppCore::new(Arc::new(NullEmitter));
    core.plugins = Arc::new(manager);
    core.capabilities = Arc::new(crate::services::CapabilityBroker::new(root.join("data")));
    (core, root)
}

fn write_settings(root: &std::path::Path, values: &Value) {
    let dir = root.join("data").join(GATEWAY_PLUGIN_ID);
    std::fs::create_dir_all(&dir).expect("settings dir");
    std::fs::write(
        dir.join("settings.json"),
        serde_json::to_vec(values).unwrap(),
    )
    .expect("settings file");
}

#[test]
fn state_resolution_covers_every_widgets_tab_state() {
    use WidgetsState::*;
    // (installed, enabled, available, running, credential, probe) -> state.
    assert_eq!(
        AppCore::resolve_widgets_state(false, true, true, true, true, true, None),
        Missing
    );
    // Present in the catalog but install-flagged off reads as missing.
    assert_eq!(
        AppCore::resolve_widgets_state(true, false, true, true, false, false, None),
        Missing
    );
    assert_eq!(
        AppCore::resolve_widgets_state(true, true, false, true, false, false, None),
        Disabled
    );
    assert_eq!(
        AppCore::resolve_widgets_state(true, true, true, false, false, false, None),
        Disabled
    );
    assert_eq!(
        AppCore::resolve_widgets_state(true, true, true, true, false, false, None),
        Stopped
    );
    // A running gateway without a stored credential cannot mint URLs.
    assert_eq!(
        AppCore::resolve_widgets_state(true, true, true, true, true, false, None),
        CredentialUnavailable
    );
    assert_eq!(
        AppCore::resolve_widgets_state(
            true,
            true,
            true,
            true,
            true,
            true,
            Some(ProbeOutcome::NotListening)
        ),
        Starting
    );
    assert_eq!(
        AppCore::resolve_widgets_state(
            true,
            true,
            true,
            true,
            true,
            true,
            Some(ProbeOutcome::BadGateway)
        ),
        Unreachable
    );
    assert_eq!(
        AppCore::resolve_widgets_state(
            true,
            true,
            true,
            true,
            true,
            true,
            Some(ProbeOutcome::AssetsMissing)
        ),
        AssetsMissing
    );
    assert_eq!(
        AppCore::resolve_widgets_state(
            true,
            true,
            true,
            true,
            true,
            true,
            Some(ProbeOutcome::Ready)
        ),
        Ready
    );
}

#[test]
fn widget_credential_rejects_placeholders_and_blanks() {
    let (core, root) = core_with_gateway();
    for (values, expected) in [
        (serde_json::json!({}), None),
        (serde_json::json!({"widgetToken": ""}), None),
        (serde_json::json!({"widgetToken": "   "}), None),
        // The redaction placeholder is never a valid credential, even
        // if it somehow ends up stored.
        (
            serde_json::json!({"widgetToken": SECRET_SETTING_PLACEHOLDER}),
            None,
        ),
        (serde_json::json!({"widgetToken": "x".repeat(4097)}), None),
        (
            serde_json::json!({"widgetToken": "  ttw_widget  "}),
            Some("ttw_widget".to_owned()),
        ),
    ] {
        assert_eq!(core.gateway_widget_credential(&values), expected);
    }
    assert_eq!(
        core.gateway_port(&serde_json::json!({})),
        GATEWAY_DEFAULT_PORT
    );
    assert_eq!(
        core.gateway_port(&serde_json::json!({"port": 19999})),
        19999
    );
    assert_eq!(
        core.gateway_port(&serde_json::json!({"port": 0})),
        GATEWAY_DEFAULT_PORT
    );
    assert_eq!(
        core.gateway_port(&serde_json::json!({"port": "bad"})),
        GATEWAY_DEFAULT_PORT
    );
    std::fs::remove_dir_all(&root).ok();
}

#[test]
fn documents_seed_defaults_and_round_trip_locally() {
    let (core, root) = core_with_gateway();
    std::fs::create_dir_all(root.join("packages/gateway/dist/widgets/cloud-overlay"))
        .expect("served dir");
    let summaries = core.widgets_documents_list().unwrap();
    assert_eq!(summaries.len(), 8);
    assert!(summaries
        .iter()
        .any(|doc| doc.id == "default-gift" && doc.behavior_type == "gift-combo"));

    let saved = core
        .widgets_documents_save(
            None,
            "My gift alert",
            &serde_json::json!({"type": "gift-combo", "visibleMs": 3000, "comboTimeoutMs": 5000, "minDiamonds": 1}),
            "<template><p>{{ name }} x{{ count }}</p></template>",
        )
        .unwrap();
    assert!(saved.diagnostics.is_empty(), "{:?}", saved.diagnostics);
    let loaded = core.widgets_documents_get(&saved.id).unwrap();
    assert_eq!(loaded.title, "My gift alert");
    assert!(loaded.template.contains("{{ count }}"));

    // Invalid templates still save as drafts but report diagnostics.
    let broken = core
        .widgets_documents_save(
            Some(&saved.id),
            "My gift alert",
            &serde_json::json!({"type": "gift-combo", "visibleMs": 3000, "comboTimeoutMs": 5000, "minDiamonds": 1}),
            "<template><p v-html=\"name\"></p></template>",
        )
        .unwrap();
    assert!(!broken.diagnostics.is_empty());

    // Scripted templates save cleanly and are flagged in summaries.
    let scripted = core
        .widgets_documents_save(
            Some(&saved.id),
            "My gift alert",
            &serde_json::json!({"type": "gift-combo", "visibleMs": 3000, "comboTimeoutMs": 5000, "minDiamonds": 1}),
            "<script setup lang=\"ts\">const label: string = 'hi';</script><template><p>{{ label }}</p></template>",
        )
        .unwrap();
    assert!(
        scripted.diagnostics.is_empty(),
        "{:?}",
        scripted.diagnostics
    );
    let summaries = core.widgets_documents_list().unwrap();
    let mine = summaries
        .iter()
        .find(|doc| doc.id == saved.id)
        .expect("saved document listed");
    assert!(mine.has_script);

    core.widgets_documents_delete(&saved.id).unwrap();
    assert!(core.widgets_documents_get(&saved.id).is_err());
    std::fs::remove_dir_all(&root).ok();
}

#[test]
fn missing_artifacts_are_rewritten_on_list() {
    let (core, root) = core_with_gateway();
    let served = root.join("packages/gateway/dist/widgets/cloud-overlay");
    std::fs::create_dir_all(&served).expect("served dir");
    let saved = core
        .widgets_documents_save(
            None,
            "Probe",
            &serde_json::json!({"type": "alert", "event": "follow", "visibleMs": 4000}),
            "<template><p>{{ name }}</p></template>",
        )
        .unwrap();
    assert!(saved.diagnostics.is_empty(), "{:?}", saved.diagnostics);
    let artifact = served.join("documents").join(format!("{}.js", saved.id));
    assert!(artifact.exists());
    std::fs::remove_file(&artifact).unwrap();
    let _ = core.widgets_documents_list().unwrap();
    assert!(artifact.exists(), "listing rewrites missing artifacts");
    std::fs::remove_dir_all(&root).ok();
}

#[test]
fn copy_document_url_needs_no_credential_but_a_served_assets_dir() {
    let (core, root) = core_with_gateway();
    assert!(core.widgets_copy_document_url("missing").is_err());
    assert!(core.widgets_copy_document_url("../evil").is_err());
    let summaries = core.widgets_documents_list().unwrap();
    // No credential is required (same-origin pages authenticate by
    // Origin), but without a served assets directory there is nowhere
    // for the runtime to load the document from: unavailable, never a
    // placeholder URL.
    write_settings(&root, &serde_json::json!({"port": 17452}));
    let error = core
        .widgets_copy_document_url(&summaries[0].id)
        .unwrap_err();
    assert!(error.to_string().contains("assets directory"), "{error}");
    assert!(!error.to_string().contains(SECRET_SETTING_PLACEHOLDER));
    std::fs::remove_dir_all(&root).ok();
}

#[test]
fn status_reports_lifecycle_states_without_a_process() {
    let (core, root) = core_with_gateway();
    // Discovered, default activation, never running: stopped, with the
    // configured (or default) port echoed for the UI.
    write_settings(&root, &serde_json::json!({"port": 19999}));
    let status = block_on_current_thread(core.widgets_status()).unwrap();
    assert_eq!(status.state, WidgetsState::Stopped);
    assert_eq!(status.port, 19999);
    // Disabled plugin: disabled, no probe attempted.
    core.set_plugin_activation(GATEWAY_PLUGIN_ID, true, false);
    let status = block_on_current_thread(core.widgets_status()).unwrap();
    assert_eq!(status.state, WidgetsState::Disabled);
    std::fs::remove_dir_all(&root).ok();
}

#[test]
fn status_reports_missing_for_unknown_plugins() {
    // An empty plugin root keeps the test hermetic: the
    // operator's real plugin directory can carry an installed
    // gateway, which would resolve to Stopped instead of
    // Missing on any machine that has run the app.
    let root = temp_root("missing");
    let manager = PluginManager::new(vec![PluginRoot {
        path: root.join("packages"),
        source: PluginSource::Development,
    }]);
    manager.scan().expect("test scan");
    let mut core = AppCore::new(Arc::new(NullEmitter));
    core.plugins = Arc::new(manager);
    let status = block_on_current_thread(core.widgets_status()).unwrap();
    assert_eq!(status.state, WidgetsState::Missing);
    assert_eq!(status.port, GATEWAY_DEFAULT_PORT);
}

#[test]
fn status_line_parsing_rejects_garbage() {
    assert_eq!(parse_http_status(b"HTTP/1.1 200 OK\r\n"), Some(200));
    assert_eq!(parse_http_status(b"HTTP/1.0 404 Not Found\n"), Some(404));
    assert_eq!(parse_http_status(b""), None);
    assert_eq!(parse_http_status(b"not http at all"), None);
    assert_eq!(parse_http_status(b"HTTP/1.1 nope\r\n"), None);
    assert_eq!(parse_http_status(b"\xff\xfe binary"), None);
}

/// Minimal single-threaded block_on so status/probe tests need no
/// runtime fixture. The futures only touch loopback TCP.
fn block_on_current_thread<F: std::future::Future>(future: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("test runtime")
        .block_on(future)
}

/// Serves canned `(path-prefix, status)` answers on loopback until
/// `hits` connections complete. Returns the bound port.
fn serve_canned(responses: Vec<(&'static str, u16)>, hits: usize) -> u16 {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("loopback listener");
    let port = listener.local_addr().expect("port").port();
    std::thread::spawn(move || {
        listener.set_nonblocking(false).expect("blocking listener");
        for _ in 0..hits {
            let Ok((mut stream, _)) = listener.accept() else {
                break;
            };
            use std::io::{Read, Write};
            let mut request = vec![0u8; 4096];
            let Ok(read) = stream.read(&mut request) else {
                continue;
            };
            let head = String::from_utf8_lossy(&request[..read]);
            let path = head.split_whitespace().nth(1).unwrap_or("/");
            let status = responses
                .iter()
                .find(|(prefix, _)| path.starts_with(prefix))
                .map(|(_, status)| *status)
                .unwrap_or(404);
            let reason = if status == 200 { "OK" } else { "Not Found" };
            let body = if status == 200 { "ok" } else { "missing" };
            let _ = write!(
                stream,
                "HTTP/1.0 {status} {reason}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
        }
    });
    port
}

#[test]
fn probe_classifies_listeners_and_refusals() {
    // Nothing listening: refused fast (TEST-NET port stays closed).
    let outcome = block_on_current_thread(probe_gateway("127.0.0.1".parse().unwrap(), 9));
    assert_eq!(outcome, ProbeOutcome::NotListening);
    // Healthy gateway shape: /health plus every bundle answers 200.
    let port = serve_canned(
        vec![("/health", 200), ("/widgets/", 200)],
        1 + PROBE_WIDGETS.len(),
    );
    let outcome = block_on_current_thread(probe_gateway("127.0.0.1".parse().unwrap(), port));
    assert_eq!(outcome, ProbeOutcome::Ready);
    // Health OK but bundles missing: assets missing, not unreachable.
    let port = serve_canned(vec![("/health", 200)], 2);
    let outcome = block_on_current_thread(probe_gateway("127.0.0.1".parse().unwrap(), port));
    assert_eq!(outcome, ProbeOutcome::AssetsMissing);
    // Wrong answers on a live socket: bad gateway, not starting.
    let port = serve_canned(vec![("/health", 500)], 1);
    let outcome = block_on_current_thread(probe_gateway("127.0.0.1".parse().unwrap(), port));
    assert_eq!(outcome, ProbeOutcome::BadGateway);
}
