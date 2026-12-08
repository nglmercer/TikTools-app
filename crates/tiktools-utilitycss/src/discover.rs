//! Deterministic discovery of supported source files.

use std::{
    fs,
    path::{Path, PathBuf},
};

use crate::diagnostics::{error, UtilityCssError};

pub(crate) const SOURCE_EXTENSIONS: &[&str] =
    &["html", "htm", "js", "jsx", "ts", "tsx", "vue", "svelte"];
pub(crate) const IGNORED_DIRECTORIES: &[&str] = &[".git", "dist", "node_modules", "target"];
/// Ignore list for plugin package compilation: packaged interfaces ship their compiled
/// UI under `ui/dist`, so `dist` must scan. The rest stay ignored.
pub(crate) const PLUGIN_IGNORED_DIRECTORIES: &[&str] =
    &[".devcache", ".git", "node_modules", "target"];

fn supported_source(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| SOURCE_EXTENSIONS.contains(&extension))
}

fn discover_input(
    path: &Path,
    ignored: &[&str],
    files: &mut Vec<PathBuf>,
) -> Result<(), UtilityCssError> {
    if path.is_file() {
        if supported_source(path) {
            files.push(path.to_path_buf());
        }
        return Ok(());
    }
    if !path.is_dir() {
        return Err(error(format!(
            "utility CSS input does not exist: {}",
            path.display()
        )));
    }
    let mut entries = fs::read_dir(path)
        .map_err(|io| {
            error(format!(
                "cannot read utility CSS input {}: {io}",
                path.display()
            ))
        })?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|io| {
            error(format!(
                "cannot read utility CSS input {}: {io}",
                path.display()
            ))
        })?;
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let child = entry.path();
        if child.is_dir()
            && child
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| ignored.contains(&name))
        {
            continue;
        }
        discover_input(&child, ignored, files)?;
    }
    Ok(())
}

/// Discovers supported source files under every input path in deterministic order.
pub fn discover_sources(inputs: &[PathBuf]) -> Result<Vec<PathBuf>, UtilityCssError> {
    discover_sources_with_ignores(inputs, IGNORED_DIRECTORIES)
}

/// Discovers supported source files, dropping every file under an excluded path.
///
/// Exclusion is by canonical path prefix, so a bundle whose scan roots are a
/// superset of another bundle's roots can carve the other's subtrees out
/// instead of generating the same utilities twice. Missing exclude paths are
/// errors: a typo must fail the build rather than silently scan everything.
pub fn discover_sources_with_excludes(
    inputs: &[PathBuf],
    ignored: &[&str],
    excludes: &[PathBuf],
) -> Result<Vec<PathBuf>, UtilityCssError> {
    let files = discover_sources_with_ignores(inputs, ignored)?;
    if excludes.is_empty() {
        return Ok(files);
    }
    let mut boundaries = Vec::with_capacity(excludes.len());
    for exclude in excludes {
        let canonical = std::fs::canonicalize(exclude).map_err(|io| {
            error(format!(
                "utility CSS exclude path does not exist: {}: {io}",
                exclude.display()
            ))
        })?;
        boundaries.push(canonical);
    }
    Ok(files
        .into_iter()
        .filter(|file| {
            let canonical = std::fs::canonicalize(file).unwrap_or_else(|_| file.clone());
            !boundaries.iter().any(|bound| canonical.starts_with(bound))
        })
        .collect())
}

/// Discovery with an explicit ignore list: plugin packages ship their compiled UI under
/// `ui/dist`, so plugin compilation passes a list without `dist`, while host development
/// scanning keeps ignoring build outputs.
pub fn discover_sources_with_ignores(
    inputs: &[PathBuf],
    ignored: &[&str],
) -> Result<Vec<PathBuf>, UtilityCssError> {
    let mut files = Vec::new();
    for input in inputs {
        discover_input(input, ignored, &mut files)?;
    }
    files.sort();
    files.dedup();
    Ok(files)
}
