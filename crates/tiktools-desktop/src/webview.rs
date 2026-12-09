use std::{
    borrow::Cow,
    env, fs,
    path::{Path, PathBuf},
    sync::Arc,
};

use percent_encoding::percent_decode_str;
use std::fmt;
use url::Url;
use wry::http::{
    header::{CACHE_CONTROL, CONTENT_TYPE},
    Request, Response, StatusCode,
};

const PACKAGED_ASSET_SCHEME: &str = "tiktools";
const PACKAGED_ASSET_HOST: &str = "app";
const WINDOWS_PACKAGED_ASSET_HOST: &str = "tiktools.localhost";
/// Wry serves custom protocols on Windows through WebView2, which cannot
/// handle arbitrary schemes. It rewrites `{scheme}://{rest}` to
/// `http://{scheme}.{rest}` (see `custom_protocol_workaround` in wry), so
/// `tiktools://app/index.html` reaches the WebView as
/// `http://tiktools.app/index.html`.
const WINDOWS_WORKAROUND_HOST: &str = "tiktools.app";
/// Runs before any page script in the main WebView: forwards the
/// conventional refresh/inspector shortcuts to the host. Refresh needs no
/// transport (`location.reload()` triggers the normal Started/Ready
/// lifecycle); devtools needs one tiny IPC message routed by the desktop
/// layer, never by the control plane. The transport itself is only read,
/// never replaced: on WebKitGTK `window.ipc` is a non-configurable
/// property installed before init scripts run.
pub(crate) const MAIN_INIT_SCRIPT: &str = r#"(function () {
  'use strict';
  function isReloadKey(e) {
    if (e.key === 'F5') return true;
    return (e.ctrlKey || e.metaKey) && !e.shiftKey && (e.key === 'r' || e.key === 'R');
  }
  function isDevtoolsKey(e) {
    if (e.key === 'F12') return true;
    return (e.ctrlKey || e.metaKey) && e.shiftKey && (e.key === 'I' || e.key === 'i');
  }
  window.addEventListener('keydown', function (e) {
    try {
      if (isReloadKey(e)) {
        e.preventDefault();
        window.location.reload();
      } else if (isDevtoolsKey(e)) {
        e.preventDefault();
        if (window.ipc && typeof window.ipc.postMessage === 'function') {
          window.ipc.postMessage('{"type":"open-devtools"}');
        }
      }
    } catch (err) { /* never break page input */ }
  }, true);
})();"#;

const PACKAGED_CONTENT_SECURITY_POLICY: &str = concat!(
    "default-src 'self'; ",
    "base-uri 'none'; ",
    "object-src 'none'; ",
    "frame-ancestors 'none'; ",
    // Both the custom scheme and its Windows WebView2 rewrite (see
    // `WINDOWS_WORKAROUND_HOST`): a `tiktools-plugin:` scheme source never
    // matches the rewritten `http:` frame URLs. Loopback http sources
    // frame the Event Gateway widget preview (scripted editor preview);
    // the gateway binds loopback only and serves that page under its
    // own strict CSP.
    "frame-src tiktools-plugin: http://tiktools-plugin.app http://127.0.0.1:* http://localhost:* http://[::1]:*; ",
    "form-action 'none'; ",
    "script-src 'self'; ",
    "style-src 'self' 'unsafe-inline'; ",
    "img-src 'self' data: https:; ",
    "font-src 'self' data: https:; ",
    "media-src 'self' blob:; ",
    "connect-src 'self' http://localhost:* http://127.0.0.1:* http://[::1]:* ",
    "ws://localhost:* ws://127.0.0.1:* ws://[::1]:* https: wss:"
);

#[derive(Debug)]
pub enum FrontendSourceError {
    DevelopmentUrl {
        variable: String,
        reason: String,
    },
    AssetsMissing {
        executable_directory: Option<PathBuf>,
        expected_web_directory: PathBuf,
        expected_index: PathBuf,
    },
}

impl fmt::Display for FrontendSourceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DevelopmentUrl { variable, reason } => {
                write!(formatter, "{variable} is invalid: {reason}")
            }
            Self::AssetsMissing {
                executable_directory,
                expected_web_directory,
                expected_index,
            } => {
                writeln!(formatter, "TikTools frontend assets were not found.")?;
                if let Some(directory) = executable_directory {
                    writeln!(
                        formatter,
                        "Detected executable directory:\n{}",
                        directory.display()
                    )?;
                }
                writeln!(
                    formatter,
                    "Expected web directory:\n{}\nExpected index file:\n{}",
                    expected_web_directory.display(),
                    expected_index.display()
                )?;
                write!(
                    formatter,
                    "Keep tiktools-desktop.exe inside the extracted TikTools folder."
                )
            }
        }
    }
}

impl std::error::Error for FrontendSourceError {}

#[derive(Clone)]
pub enum FrontendSource {
    DevelopmentServer(Url),
    EmbeddedAssets { root: Arc<PathBuf> },
}

impl FrontendSource {
    pub fn from_environment() -> Result<Self, FrontendSourceError> {
        for variable in ["TIKTOOLS_DEV_URL", "TIKTOOLS_FRONTEND_URL"] {
            if let Some(value) = env::var_os(variable) {
                if !cfg!(debug_assertions) {
                    return Err(FrontendSourceError::DevelopmentUrl {
                        variable: variable.to_owned(),
                        reason: "release builds use packaged assets".to_owned(),
                    });
                }
                let value = value.to_string_lossy();
                let url =
                    Url::parse(&value).map_err(|error| FrontendSourceError::DevelopmentUrl {
                        variable: variable.to_owned(),
                        reason: format!("not a URL: {error}"),
                    })?;
                if !matches!(url.scheme(), "http" | "https") {
                    return Err(FrontendSourceError::DevelopmentUrl {
                        variable: variable.to_owned(),
                        reason: "must use http or https".to_owned(),
                    });
                }
                if !is_loopback_url(&url) {
                    return Err(FrontendSourceError::DevelopmentUrl {
                        variable: variable.to_owned(),
                        reason: "must point to localhost, 127.0.0.1, or ::1".to_owned(),
                    });
                }
                if !url.username().is_empty() || url.password().is_some() {
                    return Err(FrontendSourceError::DevelopmentUrl {
                        variable: variable.to_owned(),
                        reason: "cannot contain embedded credentials".to_owned(),
                    });
                }
                return Ok(Self::DevelopmentServer(url));
            }
        }

        let executable = env::current_exe().ok();
        let executable_directory = executable
            .as_deref()
            .and_then(Path::parent)
            .map(Path::to_path_buf);
        let expected_web_directory = executable_directory
            .clone()
            .unwrap_or_else(|| PathBuf::from("<executable directory>"))
            .join("web");
        let expected_index = expected_web_directory.join("index.html");
        let mut candidates = vec![executable.as_deref().and_then(packaged_asset_root)];
        // Development-only roots are useful while iterating with `cargo run`.
        // Release lookup is intentionally executable-relative.
        if cfg!(debug_assertions) {
            candidates.insert(0, env::var_os("TIKTOOLS_WEB_ROOT").map(PathBuf::from));
            candidates.push(
                executable_directory
                    .as_deref()
                    .map(|directory| directory.join("dist").join("web")),
            );
            candidates.push(env::current_dir().ok().map(|path| path.join("dist/web")));
        }
        let root = candidates
            .into_iter()
            .flatten()
            .map(make_absolute)
            .find(|path| path.join("index.html").is_file())
            .ok_or(FrontendSourceError::AssetsMissing {
                executable_directory,
                expected_web_directory,
                expected_index,
            })?;
        Ok(Self::EmbeddedAssets {
            root: Arc::new(root),
        })
    }

    pub fn url(&self) -> Url {
        match self {
            Self::DevelopmentServer(url) => url.clone(),
            Self::EmbeddedAssets { .. } => Url::parse("tiktools://app/index.html")
                .expect("static TikTools asset URL should be valid"),
        }
    }

    pub fn asset_server(&self) -> Option<AssetServer> {
        match self {
            Self::DevelopmentServer(_) => None,
            Self::EmbeddedAssets { root } => Some(AssetServer { root: root.clone() }),
        }
    }

    /// Returns whether a navigation remains inside the frontend origin that
    /// was selected for this window. The IPC bridge is only safe while this
    /// policy holds, so every navigation and new-window request is checked by
    /// the desktop layer.
    pub fn allows_navigation(&self, raw_url: &str) -> bool {
        let Ok(url) = Url::parse(raw_url) else {
            return false;
        };
        match self {
            Self::DevelopmentServer(expected) => same_origin(expected, &url),
            Self::EmbeddedAssets { .. } => {
                (url.scheme() == PACKAGED_ASSET_SCHEME
                    && url.host_str() == Some(PACKAGED_ASSET_HOST))
                    || (url.scheme() == "http"
                        && (url.host_str() == Some(WINDOWS_PACKAGED_ASSET_HOST)
                            || url.host_str() == Some(WINDOWS_WORKAROUND_HOST)))
            }
        }
    }
}

pub fn packaged_asset_root(executable: &Path) -> Option<PathBuf> {
    executable
        .parent()
        .map(|directory| tiktools_core::paths::resource_path(directory, "web"))
}

#[derive(Clone)]
pub struct AssetServer {
    root: Arc<PathBuf>,
}

impl AssetServer {
    pub fn respond(&self, request: Request<Vec<u8>>) -> Response<Cow<'static, [u8]>> {
        let path = match requested_path(request.uri().path()) {
            Ok(path) => path,
            Err(error) => return error_response(StatusCode::BAD_REQUEST, error),
        };
        let root = match fs::canonicalize(self.root.as_path()) {
            Ok(root) => root,
            Err(error) => {
                return error_response(StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
            }
        };
        let candidate = root.join(&path);
        let canonical = match fs::canonicalize(&candidate) {
            Ok(path) => path,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return error_response(StatusCode::NOT_FOUND, "asset not found".to_owned());
            }
            Err(error) => {
                return error_response(StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
            }
        };
        if !canonical.starts_with(&root) || !canonical.is_file() {
            return error_response(
                StatusCode::FORBIDDEN,
                "asset path escapes frontend root".to_owned(),
            );
        }
        let bytes = match fs::read(&canonical) {
            Ok(bytes) => bytes,
            Err(error) => {
                return error_response(StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
            }
        };
        Response::builder()
            .status(StatusCode::OK)
            .header(CONTENT_TYPE, content_type(&canonical))
            .header(CACHE_CONTROL, cache_control(&path))
            .header("content-security-policy", PACKAGED_CONTENT_SECURITY_POLICY)
            .body(Cow::Owned(bytes))
            .expect("asset response builder should accept static headers")
    }
}

fn same_origin(expected: &Url, actual: &Url) -> bool {
    expected.scheme() == actual.scheme()
        && expected.host() == actual.host()
        && expected.port_or_known_default() == actual.port_or_known_default()
        && actual.username().is_empty()
        && actual.password().is_none()
}

fn is_loopback_url(url: &Url) -> bool {
    let Some(host) = url.host_str() else {
        return false;
    };
    host.eq_ignore_ascii_case("localhost")
        || host
            .parse::<std::net::IpAddr>()
            .map(|address| address.is_loopback())
            .unwrap_or(false)
}

pub(crate) fn requested_path(raw: &str) -> Result<PathBuf, String> {
    let decoded = percent_decode_str(raw)
        .decode_utf8()
        .map_err(|_| "asset URL is not valid UTF-8".to_owned())?;
    let decoded = decoded.trim_start_matches('/');
    let decoded = if decoded.is_empty() {
        "index.html"
    } else {
        decoded
    };
    if decoded.contains('\\') || decoded.contains('\0') || decoded.starts_with('/') {
        return Err("invalid asset path".to_owned());
    }
    let path = Path::new(decoded);
    if path.components().any(|component| {
        matches!(
            component,
            std::path::Component::ParentDir | std::path::Component::RootDir
        )
    }) {
        return Err("asset path traversal is not allowed".to_owned());
    }
    Ok(path.to_owned())
}

pub(crate) fn content_type(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|extension| extension.to_str())
        .unwrap_or_default()
    {
        "html" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" => "application/json; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        "wasm" => "application/wasm",
        _ => "application/octet-stream",
    }
}

/// The entry document must be revalidated after every rebuild: it is the
/// file that names the current content-hashed JS/CSS bundles. Serving a
/// cached `index.html` pointed at assets a new build already removed is the
/// classic "styles work in dev, not in the packaged app" failure. Vite's
/// `assets/*` names are content hashed, so those can be cached forever.
fn cache_control(path: &Path) -> &'static str {
    if path.starts_with("assets") {
        "public, max-age=31536000, immutable"
    } else {
        "no-store"
    }
}

pub(crate) fn error_response(status: StatusCode, message: String) -> Response<Cow<'static, [u8]>> {
    Response::builder()
        .status(status)
        .header(CONTENT_TYPE, "text/plain; charset=utf-8")
        .body(Cow::Owned(message.into_bytes()))
        .expect("error response builder should accept static headers")
}

fn make_absolute(path: PathBuf) -> PathBuf {
    if path.is_absolute() {
        path
    } else {
        env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(path)
    }
}

#[cfg(test)]
mod tests {
    use std::{
        fs,
        time::{SystemTime, UNIX_EPOCH},
    };

    use super::*;

    #[test]
    fn rejects_asset_traversal() {
        assert!(requested_path("/../secret").is_err());
        assert!(requested_path("/%2e%2e/secret").is_err());
        assert_eq!(requested_path("/").unwrap(), PathBuf::from("index.html"));
    }

    #[test]
    fn serves_files_from_the_runtime_asset_root() {
        let suffix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = env::temp_dir().join(format!("tiktools-assets-{suffix}"));
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("index.html"), "ok").unwrap();
        fs::create_dir_all(root.join("assets")).unwrap();
        fs::write(root.join("assets/app-1234abcd.css"), "body{}").unwrap();
        let server = AssetServer {
            root: Arc::new(root.clone()),
        };
        let response = server.respond(
            Request::builder()
                .uri("/index.html")
                .body(Vec::new())
                .unwrap(),
        );
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response.body().as_ref(), b"ok");
        assert_eq!(
            response
                .headers()
                .get("content-security-policy")
                .and_then(|value| value.to_str().ok()),
            Some(PACKAGED_CONTENT_SECURITY_POLICY)
        );
        assert_eq!(
            response
                .headers()
                .get("cache-control")
                .and_then(|value| value.to_str().ok()),
            Some("no-store")
        );
        let hashed = server.respond(
            Request::builder()
                .uri("/assets/app-1234abcd.css")
                .body(Vec::new())
                .unwrap(),
        );
        assert_eq!(hashed.status(), StatusCode::OK);
        assert_eq!(
            hashed
                .headers()
                .get("cache-control")
                .and_then(|value| value.to_str().ok()),
            Some("public, max-age=31536000, immutable")
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn main_init_script_forwards_shortcuts_without_touching_ipc() {
        // F5 / Ctrl+R reload in-page (no host round-trip needed); F12 /
        // Ctrl+Shift+I ask the host to open devtools. The transport is
        // only read, never replaced: on WebKitGTK `window.ipc` is
        // non-configurable before init scripts run.
        let script = super::MAIN_INIT_SCRIPT;
        assert!(!script.is_empty());
        assert!(script.contains("F5"));
        assert!(script.contains("F12"));
        assert!(script.contains("location.reload"));
        assert!(script.contains("open-devtools"));
        assert!(script.contains("window.ipc && typeof window.ipc.postMessage"));
        assert!(!script.contains("window.ipc = "));
        assert!(!script.contains("delete window.ipc"));
    }

    #[test]
    fn development_frontend_is_limited_to_loopback() {
        let localhost = FrontendSource::DevelopmentServer(
            Url::parse("http://127.0.0.1:3000").expect("valid URL"),
        );
        assert!(localhost.allows_navigation("http://127.0.0.1:3000/settings"));
        assert!(!localhost.allows_navigation("http://127.0.0.1:3001/settings"));
        assert!(!localhost.allows_navigation("https://example.com/"));

        let packaged = FrontendSource::EmbeddedAssets {
            root: Arc::new(PathBuf::from("/tmp/tiktools-web")),
        };
        assert!(packaged.allows_navigation("tiktools://app/index.html"));
        assert!(packaged.allows_navigation("tiktools://app/assets/app.js"));
        assert!(packaged.allows_navigation("http://tiktools.localhost/index.html"));
        assert!(packaged.allows_navigation("http://tiktools.app/index.html"));
        assert!(packaged.allows_navigation("http://tiktools.app/assets/app.js"));
        assert!(!packaged.allows_navigation("https://example.com/"));
    }

    #[test]
    fn packaged_assets_are_relative_to_the_executable() {
        assert_eq!(
            packaged_asset_root(Path::new("C:/Apps/TikTools/tiktools-desktop.exe")),
            Some(PathBuf::from("C:/Apps/TikTools/web"))
        );
    }

    #[test]
    fn plugin_asset_mime_types_cover_bundle_extensions() {
        // Module scripts and stylesheets must never fall back to
        // `application/octet-stream`: strict engines refuse to execute a
        // module served with the wrong type, which blanks the plugin UI
        // exactly like the CORS failure this fix addresses.
        for (file, expected) in [
            ("index.html", "text/html; charset=utf-8"),
            ("app.js", "text/javascript; charset=utf-8"),
            ("app.mjs", "text/javascript; charset=utf-8"),
            ("app.css", "text/css; charset=utf-8"),
            ("data.json", "application/json; charset=utf-8"),
            ("icon.svg", "image/svg+xml"),
            ("icon.png", "image/png"),
            ("photo.jpg", "image/jpeg"),
            ("photo.jpeg", "image/jpeg"),
            ("photo.webp", "image/webp"),
            ("font.woff", "font/woff"),
            ("font.woff2", "font/woff2"),
            ("module.wasm", "application/wasm"),
        ] {
            assert_eq!(content_type(Path::new(file)), expected, "{file}");
        }
    }

    #[test]
    fn packaged_csp_frames_plugin_urls_in_both_protocol_forms() {
        // The main document embeds plugin frames; on Windows those frames
        // load through the WebView2 rewrite, which a bare scheme source
        // never matches. Both forms must be framed, and nothing else.
        let frame_src = PACKAGED_CONTENT_SECURITY_POLICY
            .split("; ")
            .find_map(|part| part.strip_prefix("frame-src"))
            .expect("frame-src missing from packaged CSP");
        assert!(frame_src.contains("tiktools-plugin:"));
        assert!(frame_src.contains("http://tiktools-plugin.app"));
        // Gateway widget preview frames: loopback http only, never a
        // bare host wildcard that would frame arbitrary origins.
        assert!(frame_src.contains("http://127.0.0.1:*"));
        assert!(frame_src.contains("http://localhost:*"));
        assert!(frame_src.contains("http://[::1]:*"));
        assert!(!frame_src.contains("http://*"));
        assert!(!frame_src.contains("'self'"));
        assert!(!frame_src.contains("https:"));
    }
}
