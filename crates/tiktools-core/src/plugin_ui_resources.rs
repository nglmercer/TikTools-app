//! Host-provided plugin UI resources embedded for every plugin asset
//! server (desktop `tiktools-plugin://` and the local-web dev adapter).
//!
//! These bytes live in core so both transports serve identical
//! `__tiktools/` resources: the vendored Vue runtime and the compiled
//! first-party `@tiktools/plugin-ui` browser modules. They are host
//! resources rather than plugin-package dependencies so isolated pages can
//! use the supported broker, tour, icon, guide, DOM-kit and JSX-runtime
//! APIs without a bundler or network access. Rebuild the modules from
//! `packages/plugin-ui/src` with `bun scripts/build-plugin-ui-host-resources.ts`
//! whenever the broker protocol or kit changes; the Vue runtime is vendored
//! from the `vue` workspace dependency and bumped deliberately with it.

use std::path::Path;

/// Vue runtime (`vue.esm-browser.prod.js`, MIT) embedded so compiled
/// single-file components can resolve their bare `vue` imports through an
/// import map without any network access.
pub const VUE_RUNTIME_BYTES: &[u8] = include_bytes!("../vendor/vue.esm-browser.prod.js");

/// Broker client (`@tiktools/plugin-ui` broker module, MIT) compiled to a
/// single ES module so no-build plugins can talk to the host without
/// bundling.
pub const BROKER_CLIENT_BYTES: &[u8] = include_bytes!("../vendor/broker.js");

const PLUGIN_UI_BROKER_BYTES: &[u8] = include_bytes!("../vendor/plugin-ui/broker.js");
const PLUGIN_UI_GUIDES_BYTES: &[u8] = include_bytes!("../vendor/plugin-ui/guides.js");
const PLUGIN_UI_ICONS_BYTES: &[u8] = include_bytes!("../vendor/plugin-ui/icons.js");
const PLUGIN_UI_KIT_BYTES: &[u8] = include_bytes!("../vendor/plugin-ui/kit.js");
const PLUGIN_UI_JSX_RUNTIME_BYTES: &[u8] = include_bytes!("../vendor/plugin-ui/jsx-runtime.js");
const PLUGIN_UI_STYLES_BYTES: &[u8] = include_bytes!("../vendor/plugin-ui/styles.js");
const PLUGIN_UI_TOUR_BYTES: &[u8] = include_bytes!("../vendor/plugin-ui/tour.js");
const PLUGIN_UI_UTILITY_BYTES: &[u8] = include_bytes!("../vendor/plugin-ui/utility.generated.js");
const PLUGIN_UI_KIT_CSS_BYTES: &[u8] = include_bytes!("../vendor/plugin-ui/kit.css");

/// Embedded bytes for a `plugin-ui/<module>` host resource, when the
/// relative path names one of the vendored first-party modules.
pub fn plugin_ui_module_bytes(relative: &Path) -> Option<&'static [u8]> {
    match relative.to_str()? {
        "plugin-ui/broker.js" => Some(PLUGIN_UI_BROKER_BYTES),
        "plugin-ui/guides.js" => Some(PLUGIN_UI_GUIDES_BYTES),
        "plugin-ui/icons.js" => Some(PLUGIN_UI_ICONS_BYTES),
        "plugin-ui/kit.js" => Some(PLUGIN_UI_KIT_BYTES),
        "plugin-ui/jsx-runtime.js" => Some(PLUGIN_UI_JSX_RUNTIME_BYTES),
        "plugin-ui/styles.js" => Some(PLUGIN_UI_STYLES_BYTES),
        "plugin-ui/tour.js" => Some(PLUGIN_UI_TOUR_BYTES),
        "plugin-ui/utility.generated.js" => Some(PLUGIN_UI_UTILITY_BYTES),
        "plugin-ui/kit.css" => Some(PLUGIN_UI_KIT_CSS_BYTES),
        _ => None,
    }
}
