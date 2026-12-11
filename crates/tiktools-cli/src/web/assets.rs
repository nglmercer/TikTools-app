use super::{
    header, json, App, Arc, Body, ControlClient, HeaderMap, HeaderValue, IntoResponse, Path,
    PathBuf, Request, Response, State, StatusCode, PAIR_PAGE,
};
use tiktools_core::plugin_ui_resources::{
    plugin_ui_module_bytes, BROKER_CLIENT_BYTES, VUE_RUNTIME_BYTES,
};

pub(super) async fn asset(
    State(app): State<Arc<App>>,
    headers: HeaderMap,
    request: Request,
) -> Response {
    if request.uri().path().starts_with("/__plugins/") {
        return plugin_asset(app, headers, request).await;
    }
    if is_host_resource_path(request.uri().path()) {
        return plugin_host_resource(app, headers, request).await;
    }
    if !app.authorized(&headers) {
        return (
            [(header::CONTENT_TYPE, "text/html; charset=utf-8")],
            PAIR_PAGE,
        )
            .into_response();
    }
    let raw = request.uri().path();
    // URL decoding is deliberately disallowed for static paths in the first adapter.
    if raw.contains('%') || raw.contains('\\') || raw.split('/').any(|part| part == "..") {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let path = app.root.join(raw.trim_start_matches('/'));
    let path = if raw == "/" {
        app.root.join("index.html")
    } else {
        path
    };
    let path = match tokio::fs::canonicalize(path).await {
        Ok(path) if path.starts_with(&app.root) && path.is_file() => path,
        _ => return StatusCode::NOT_FOUND.into_response(),
    };
    let mime = match path.extension().and_then(|ext| ext.to_str()).unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "js" => "text/javascript",
        "css" => "text/css",
        "json" => "application/json",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "woff2" => "font/woff2",
        _ => "application/octet-stream",
    };
    if !matches!(tokio::fs::metadata(&path).await, Ok(meta) if meta.len() <= 32 * 1024 * 1024) {
        return StatusCode::NOT_FOUND.into_response();
    }
    if path == app.root.join("index.html") {
        return match tokio::fs::read_to_string(path).await {
            Ok(html) => (
                [(header::CONTENT_TYPE, mime)],
                html.replacen(
                    "<head>",
                    &format!("<head><meta name=\"tiktools-transport\" content=\"local-web\"><meta name=\"tiktools-plugin-assets\" content=\"/__plugins/{}/\">", app.asset_token),
                    1,
                ),
            )
                .into_response(),
            Err(_) => StatusCode::NOT_FOUND.into_response(),
        };
    }
    match tokio::fs::read(path).await {
        Ok(bytes) if bytes.len() <= 32 * 1024 * 1024 => {
            ([(header::CONTENT_TYPE, mime)], Body::from(bytes)).into_response()
        }
        _ => StatusCode::NOT_FOUND.into_response(),
    }
}

// The opaque iframe receives an asset-only random prefix, never the HTTP session
// cookie. This lets module requests omit credentials while the broker remains
// its only way to request control operations. Tokens expire with the session.
/// Resolves `file` inside a plugin's asset root, or `None` when it is
/// missing, not a regular file, or escapes the root (including through
/// symlinks). Both sides are canonicalized: comparing a canonical file
/// against a raw root fails for Windows `\\?\` paths and for data
/// directories reached through a symlink.
pub(super) async fn resolve_plugin_asset(root: &Path, file: &str) -> Option<PathBuf> {
    let root = tokio::fs::canonicalize(root).await.ok()?;
    let path = tokio::fs::canonicalize(root.join(file)).await.ok()?;
    (path.starts_with(&root) && path.is_file()).then_some(path)
}

fn plugin_mime(path: &Path) -> &'static str {
    match path.extension().and_then(|ext| ext.to_str()).unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" => "application/json",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "woff2" => "font/woff2",
        "woff" => "font/woff",
        _ => "application/octet-stream",
    }
}

/// Plugin asset responses carry `Access-Control-Allow-Origin: *` like the
/// desktop asset server: sandboxed plugin frames have an opaque (`null`)
/// origin, and strict engines CORS-check their subresource loads. The
/// unguessable asset-token prefix plus the session check in `plugin_asset`
/// are what keep other origins out, not this header.
pub(super) fn plugin_response(status: StatusCode, mime: &'static str, body: Vec<u8>) -> Response {
    let mut response = (status, Body::from(body)).into_response();
    let headers = response.headers_mut();
    headers.insert(header::CONTENT_TYPE, HeaderValue::from_static(mime));
    headers.insert(
        header::ACCESS_CONTROL_ALLOW_ORIGIN,
        HeaderValue::from_static("*"),
    );
    headers.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static(super::LOCAL_WEB_PLUGIN_CONTENT_SECURITY_POLICY),
    );
    response
}

fn plugin_error(status: StatusCode, message: &str) -> Response {
    plugin_response(
        status,
        "text/plain; charset=utf-8",
        message.as_bytes().to_vec(),
    )
}

/// Resolves one `__tiktools/` host resource to `(mime, bytes)`: the embedded
/// Vue runtime, broker client and plugin-ui modules first, then the plugin's
/// compiled artifacts (`sfc/**`, scoped styles) inside its style cache. This
/// mirrors `serve_host_resource` in the desktop asset server so dev plugin
/// pages load identically over local-web.
pub(super) async fn host_resource_bytes(
    relative: &str,
    style_cache: &Path,
) -> Option<(&'static str, Vec<u8>)> {
    if relative == "vue.js" {
        return Some(("text/javascript; charset=utf-8", VUE_RUNTIME_BYTES.to_vec()));
    }
    if relative == "broker.js" {
        return Some((
            "text/javascript; charset=utf-8",
            BROKER_CLIENT_BYTES.to_vec(),
        ));
    }
    if let Some(bytes) = plugin_ui_module_bytes(Path::new(relative)) {
        let mime = if relative.ends_with(".css") {
            "text/css; charset=utf-8"
        } else {
            "text/javascript; charset=utf-8"
        };
        return Some((mime, bytes.to_vec()));
    }
    let canonical = resolve_plugin_asset(style_cache, relative).await?;
    if !matches!(tokio::fs::metadata(&canonical).await, Ok(meta) if meta.len() <= 8 * 1024 * 1024) {
        return None;
    }
    let mime = plugin_mime(&canonical);
    let bytes = tokio::fs::read(canonical).await.ok()?;
    Some((mime, bytes))
}

async fn host_resource_response(relative: &str, style_cache: &str) -> Response {
    match host_resource_bytes(relative, Path::new(style_cache)).await {
        Some((mime, bytes)) => plugin_response(StatusCode::OK, mime, bytes),
        None => plugin_error(StatusCode::NOT_FOUND, "plugin host resource not found"),
    }
}

fn plugin_session_valid(app: &App, headers: &HeaderMap) -> bool {
    let valid_session = app
        .auth
        .lock()
        .map(|auth| auth.session_valid())
        .unwrap_or(false);
    valid_session
        && !headers
            .get(header::ORIGIN)
            .is_some_and(|value| value != "null" && value != app.origin.as_str())
}

/// Whether `path` is a host-resource request (`/<plugin-id>/__tiktools/<rest>`),
/// the shape compiled plugin pages use for their import map in every
/// transport. Only host resources resolve through this route — never package
/// files — and the boundary middleware applies the plugin CSP/headers to it.
pub(super) fn is_host_resource_path(path: &str) -> bool {
    let mut segments = path.split('/').filter(|segment| !segment.is_empty());
    let Some(id) = segments.next() else {
        return false;
    };
    if id.len() > 128
        || !id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte))
    {
        return false;
    }
    if segments.next() != Some("__tiktools") {
        return false;
    }
    let rest: Vec<&str> = segments.collect();
    !rest.is_empty()
        && rest
            .iter()
            .all(|segment| *segment != "." && *segment != "..")
}

async fn plugin_host_resource(app: Arc<App>, headers: HeaderMap, request: Request) -> Response {
    if !plugin_session_valid(&app, &headers) {
        return plugin_error(StatusCode::FORBIDDEN, "plugin assets unavailable");
    }
    let mut segments = request
        .uri()
        .path()
        .split('/')
        .filter(|segment| !segment.is_empty());
    let Some(id) = segments.next() else {
        return plugin_error(StatusCode::BAD_REQUEST, "invalid plugin asset path");
    };
    let _ = segments.next();
    let relative = segments.collect::<Vec<_>>().join("/");
    if relative.is_empty() || relative.contains('%') || relative.contains('\\') {
        return plugin_error(StatusCode::BAD_REQUEST, "invalid plugin asset path");
    }
    let client = match ControlClient::connect().await {
        Ok(client) => client,
        Err(_) => {
            return plugin_error(StatusCode::SERVICE_UNAVAILABLE, "plugin assets unavailable")
        }
    };
    let assets: tiktools_control_api::modules::plugins::PluginUiAssetsResult = match client
        .call("plugins.ui.assets", json!({"pluginId": id}))
        .await
    {
        Ok(assets) => assets,
        Err(_) => return plugin_error(StatusCode::NOT_FOUND, "plugin UI not found"),
    };
    host_resource_response(&relative, &assets.style_cache).await
}

async fn plugin_asset(app: Arc<App>, headers: HeaderMap, request: Request) -> Response {
    let valid_session = plugin_session_valid(&app, &headers);
    let prefix = format!("/__plugins/{}/", app.asset_token);
    let Some(rest) = request.uri().path().strip_prefix(&prefix) else {
        return plugin_error(StatusCode::NOT_FOUND, "plugin assets not found");
    };
    if !valid_session {
        return plugin_error(StatusCode::FORBIDDEN, "plugin assets unavailable");
    }
    let Some((id, file)) = rest.split_once('/') else {
        return plugin_error(StatusCode::BAD_REQUEST, "invalid plugin asset path");
    };
    if id.is_empty()
        || id.len() > 128
        || !id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte))
        || file.is_empty()
        || file.contains('%')
        || file.contains('\\')
        || file
            .split('/')
            .any(|part| part.is_empty() || part == "." || part == "..")
    {
        return plugin_error(StatusCode::BAD_REQUEST, "invalid plugin asset path");
    }
    let client = match ControlClient::connect().await {
        Ok(client) => client,
        Err(_) => {
            return plugin_error(StatusCode::SERVICE_UNAVAILABLE, "plugin assets unavailable")
        }
    };
    let assets: tiktools_control_api::modules::plugins::PluginUiAssetsResult = match client
        .call("plugins.ui.assets", json!({"pluginId":id}))
        .await
    {
        Ok(assets) => assets,
        Err(_) => return plugin_error(StatusCode::NOT_FOUND, "plugin UI not found"),
    };
    if let Some(relative) = file.strip_prefix("__tiktools/") {
        return host_resource_response(relative, &assets.style_cache).await;
    }
    let Some(canonical) = resolve_plugin_asset(Path::new(&assets.asset_root), file).await else {
        return plugin_error(StatusCode::NOT_FOUND, "plugin asset not found");
    };
    if !matches!(tokio::fs::metadata(&canonical).await, Ok(meta) if meta.len() <= 8 * 1024 * 1024) {
        return plugin_error(StatusCode::NOT_FOUND, "plugin asset not found");
    }
    let mime = plugin_mime(&canonical);
    match tokio::fs::read(canonical).await {
        Ok(bytes) => plugin_response(StatusCode::OK, mime, bytes),
        Err(_) => plugin_error(StatusCode::NOT_FOUND, "plugin asset not found"),
    }
}
