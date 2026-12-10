//! Heavy plugin artifact compilation kept outside host binaries.
//!
//! The host talks to this implementation through `tiktools-toolchain`; the
//! crate exists as a library so the compiler process and the plugin devkit
//! share exactly the same artifact layout and validation behavior.

#![forbid(unsafe_code)]

use std::path::PathBuf;

mod sfc;
mod styles;

pub use sfc::{compile_installed_plugin_sfcs, compile_plugin_sfcs_into, PLUGIN_SFC_STYLE_ARTIFACT};
pub use styles::{
    compile_installed_plugin_styles, compile_plugin_styles_into, plugin_style_cache_dir,
    PLUGIN_STYLE_ARTIFACT, PLUGIN_STYLE_FINGERPRINT, PLUGIN_STYLE_SCOPE,
};

/// Minimal store layout used by the artifact compiler. It intentionally mirrors
/// the installer layout's cache convention without depending on the installer
/// crate, which must remain lightweight enough for hosts to link.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreLayout {
    pub plugins: PathBuf,
    pub store: PathBuf,
}

impl StoreLayout {
    pub fn new(plugins: impl Into<PathBuf>, store: impl Into<PathBuf>) -> Self {
        Self {
            plugins: plugins.into(),
            store: store.into(),
        }
    }

    pub fn cache(&self) -> PathBuf {
        self.store.join("cache")
    }
}
