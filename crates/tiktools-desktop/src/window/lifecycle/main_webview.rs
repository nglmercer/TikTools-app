//! Main WebView construction and physical bounds, shared by initial startup and recovery.
//! Navigation policy and custom asset protocols remain identical.

use super::super::DesktopApp;
use super::bridge::MainIpcBridge;
#[cfg(not(target_os = "linux"))]
use crate::platform;
use std::sync::atomic::Ordering;
#[cfg(not(target_os = "linux"))]
use winit::{dpi::PhysicalSize, window::Window};
#[cfg(not(target_os = "linux"))]
use wry::dpi::{PhysicalPosition as WryPhysicalPosition, PhysicalSize as WryPhysicalSize};
#[cfg(not(target_os = "linux"))]
use wry::Rect;
use wry::{PageLoadEvent, WebViewBuilder};

const UPDATE_RELEASES_URL: &str = "https://github.com/RemakeLive/TikTools-app/releases";

fn is_update_releases_url(url: &str) -> bool {
    url == UPDATE_RELEASES_URL
}

/// Navigation policy for the editor's scripted-widget preview frame:
/// the loopback Event Gateway's widget host only. The gateway binds
/// loopback exclusively, so a loopback origin under this path is the
/// gateway page we served ourselves; anything else on loopback stays
/// blocked. The framed document runs under the gateway's own strict
/// CSP and carries no credential.
fn allows_widget_preview_navigation(raw_url: &str) -> bool {
    let Ok(url) = url::Url::parse(raw_url) else {
        return false;
    };
    if url.scheme() != "http" || !url.username().is_empty() || url.password().is_some() {
        return false;
    }
    let loopback = matches!(
        url.host_str(),
        Some("127.0.0.1" | "localhost" | "::1" | "[::1]")
    );
    loopback && url.path().starts_with("/widgets/cloud-overlay/")
}

impl DesktopApp {
    /// Builds the main frontend WebView as a child of `window` on the UI
    /// thread. The frontend URL, navigation policy, IPC bridge and asset
    /// protocols are identical for the first load and every recreate, so a
    /// recovered WebView never escapes the allowed origin and never touches
    /// `AppCore` or user data (only the WebView handle is rebuilt).
    /// Shared frontend WebView configuration: bridge, navigation policy,
    /// asset protocols and URL are identical on every platform; only the
    /// terminal embedding differs (native child window vs GTK widget).
    fn main_webview_builder(&mut self) -> Result<wry::WebViewBuilder<'_>, String> {
        let bridge = MainIpcBridge::new(self);
        let page_emitter = self.emitter.clone();
        let navigation_frontend = self.frontend.clone();
        #[cfg(all(test, feature = "live-benchmark"))]
        let base_builder = match self.benchmark_context.as_mut() {
            // Isolate benchmark cookies/localStorage/cache from the user's app.
            Some(context) => WebViewBuilder::new_with_web_context(context),
            None => WebViewBuilder::new(),
        };
        #[cfg(not(all(test, feature = "live-benchmark")))]
        let base_builder = WebViewBuilder::new();
        let mut builder = base_builder
            .with_devtools(cfg!(debug_assertions) || cfg!(feature = "devtools"))
            .with_focused(false)
            .with_autoplay(true)
            // Page-focused shortcuts (F5/Ctrl+R reload, F12/Ctrl+Shift+I
            // inspector): on Linux the child WebView holds keyboard focus,
            // so the Winit window never sees these keys. The script reloads
            // in-page and asks the host for the inspector.
            .with_initialization_script(crate::webview::MAIN_INIT_SCRIPT)
            .with_initialization_script("window.__tiktools_remote_client_available__ = false;")
            .with_navigation_handler(move |url| {
                if is_update_releases_url(&url) {
                    if let Err(error) = open::that_detached(UPDATE_RELEASES_URL) {
                        tracing::warn!(%error, "could not open the application release page");
                    }
                    return false;
                }
                // Plugin asset URLs load inline frames in the plugin tabs;
                // installation is enforced per request by the asset server.
                let allowed = navigation_frontend.allows_navigation(&url)
                    || crate::plugin_webview::assets::allows_plugin_navigation(&url)
                    || allows_widget_preview_navigation(&url);
                if !allowed {
                    tracing::warn!(url = %url, "blocked WebView navigation outside the application frontend");
                }
                allowed
            })
            .with_new_window_req_handler(move |url, _features| {
                tracing::debug!(url = %url, "blocked WebView new-window request");
                wry::NewWindowResponse::Deny
            })
            // Anchor downloads (the rule-profile export, plugin asset
            // dumps) surface through WebKit's download signal, which
            // wry only wires up when a handler is registered. Without
            // this, `download`-attribute clicks in the WebView fail
            // silently: the blob URL is never written anywhere.
            .with_download_started_handler(move |url, destination| {
                tracing::debug!(
                    url = %url,
                    destination = %destination.display(),
                    "WebView download started"
                );
                true
            })
            .with_on_page_load_handler(move |event, url| {
                match event {
                    PageLoadEvent::Started => {
                        page_emitter.advance_generation();
                        tracing::info!(url = %url, generation = page_emitter.generation.load(Ordering::Acquire), "WebView navigation Started");
                    }
                    PageLoadEvent::Finished => {
                        tracing::info!(url = %url, "WebView navigation Finished; waiting for frontend-ready");
                    }
                }
            })
            .with_ipc_handler(move |request| bridge.handle(request.body()));

        if let Some(assets) = self.frontend.asset_server() {
            builder = builder.with_custom_protocol("tiktools".to_owned(), move |_id, request| {
                assets.respond(request)
            });
        }
        // Plugin UI assets for the inline tab frames, in dev and packaged
        // builds alike (the main document URL is irrelevant: the scheme is
        // registered on the WebView itself).
        let plugin_assets =
            crate::plugin_webview::assets::SharedPluginAssetServer::new(self.core.clone());
        builder = builder.with_custom_protocol(
            crate::plugin_webview::assets::PLUGIN_ASSET_SCHEME.to_owned(),
            move |_id, request| plugin_assets.respond(request),
        );
        builder = builder.with_url(self.frontend.url().as_str());
        tracing::debug!(
            url = %self.frontend.url(),
            "creating TikTools frontend WebView"
        );
        Ok(builder)
    }

    /// Native-Wayland embedding: the webview is a regular GTK widget added to
    /// the shell's container. No bounds are passed, so wry uses plain
    /// `container.add` and GTK layout resizes the widget with the window —
    /// there is no manual bounds management on this platform at all.
    #[cfg(target_os = "linux")]
    pub(super) fn build_main_webview_gtk(
        &mut self,
        container: &gtk::Box,
    ) -> Result<wry::WebView, String> {
        use wry::WebViewBuilderExtUnix;
        let builder = self.main_webview_builder()?;
        builder
            .build_gtk(container)
            .map_err(|error| format!("could not create Wry WebView: {error}"))
    }

    #[cfg(not(target_os = "linux"))]
    pub(super) fn build_main_webview(&mut self, window: &Window) -> Result<wry::WebView, String> {
        let initial_size = window.inner_size();
        let builder = self.main_webview_builder()?.with_bounds(Rect {
            position: WryPhysicalPosition::new(0, 0).into(),
            size: WryPhysicalSize::new(initial_size.width.max(1), initial_size.height.max(1))
                .into(),
        });
        platform::build_webview(builder, window)
            .map_err(|error| format!("could not create Wry WebView: {error}"))
    }

    #[cfg(not(target_os = "linux"))]
    pub(super) fn resize_webview(&self, size: PhysicalSize<u32>) {
        let Some(webview) = self.webview.as_ref() else {
            return;
        };
        let bounds = Rect {
            position: WryPhysicalPosition::new(0, 0).into(),
            size: WryPhysicalSize::new(size.width.max(1), size.height.max(1)).into(),
        };
        if let Err(error) = webview.set_bounds(bounds) {
            tracing::debug!(%error, "could not resize WebView");
        }
    }
}

#[cfg(test)]
mod widget_preview_navigation_tests {
    use super::*;

    #[test]
    fn loopback_gateway_widget_paths_are_allowed() {
        for url in [
            "http://127.0.0.1:17452/widgets/cloud-overlay/#doc=abc&demo=1",
            "http://localhost:17452/widgets/cloud-overlay/documents/x.js",
            "http://[::1]:9999/widgets/cloud-overlay/",
        ] {
            assert!(allows_widget_preview_navigation(url), "{url}");
        }
    }

    #[test]
    fn everything_else_on_loopback_stays_blocked() {
        for url in [
            "http://127.0.0.1:17452/health",
            "http://127.0.0.1:17452/widgets/follow/",
            "http://127.0.0.1:17452/widgets/cloud-overlay-evil/",
            "https://127.0.0.1:17452/widgets/cloud-overlay/",
            "http://user@127.0.0.1:17452/widgets/cloud-overlay/",
            "http://127.0.0.1.evil.example:17452/widgets/cloud-overlay/",
            "http://example.com/widgets/cloud-overlay/",
            "not a url",
        ] {
            assert!(!allows_widget_preview_navigation(url), "{url}");
        }
    }
}

#[cfg(test)]
mod update_release_link_tests {
    use super::*;

    #[test]
    fn only_the_fixed_release_page_opens_externally() {
        assert!(is_update_releases_url(UPDATE_RELEASES_URL));
        for url in [
            "http://github.com/RemakeLive/TikTools-app/releases",
            "https://github.com/RemakeLive/TikTools-app/releases?next=evil",
            "https://github.com.evil.example/RemakeLive/TikTools-app/releases",
            "https://github.com/RemakeLive/TikTools-app/releases/other",
        ] {
            assert!(!is_update_releases_url(url));
        }
    }
}
