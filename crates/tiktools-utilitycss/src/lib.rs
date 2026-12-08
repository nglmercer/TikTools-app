//! Build-time utility CSS compilation for TikTools browser surfaces.
//!
//! The compiler stays in Rust and the filesystem is deliberately outside the
//! upstream compiler facade: this crate only discovers deterministic source
//! files, feeds their bytes to `utilitycss-compiler`, and serializes the result.

#![forbid(unsafe_code)]

mod compile;
mod diagnostics;
mod discover;
mod extract;
mod plugin;

pub use compile::{
    compile_inputs, compile_inputs_with_stylesheet, compile_inputs_with_stylesheets,
    compile_inputs_with_stylesheets_and_excludes,
};
pub use diagnostics::{UtilityBuild, UtilityCssError, UtilityDiagnostic};
pub use discover::{
    discover_sources, discover_sources_with_excludes, discover_sources_with_ignores,
};
pub use extract::{extract_static_candidates, StaticExtractionMode};
pub use plugin::{compile_plugin_styles, PluginStyleBuild, PluginStyleInput};

#[cfg(test)]
mod tests;
