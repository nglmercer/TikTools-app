use std::{
    env, fs, io,
    path::{Path, PathBuf},
    sync::Arc,
};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
pub use tiktools_core::control::DoctorReport;
pub use tiktools_core::control::InputAccessResult;
use tiktools_core::AppCore;

use crate::{
    error::ApiError,
    modules::{Empty, OkResult},
    router::ControlRouter,
};

/// Largest text export accepted through `system.saveFile`. The RPC
/// is reachable from the WebView, so the payload stays bounded.
const MAX_SAVE_FILE_BYTES: usize = 8 * 1024 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ShutdownResult {
    pub ok: bool,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct SaveFileParams {
    pub filename: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct SaveFileResult {
    pub ok: bool,
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct RevealFileParams {
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct RevealFileResult {
    pub ok: bool,
}

pub fn register(router: &mut ControlRouter) {
    router.register_typed::<Empty, Value, _, _>(
        "system.info",
        "Host info: version, features, paths, pid",
        false,
        |core: Arc<AppCore>, _params: Empty| async move {
            Ok::<Value, ApiError>(core.system_info())
        },
    );
    router.register_typed::<Empty, Value, _, _>(
        "system.health",
        "Liveness summary: status, live, plugin and processor counts",
        false,
        |core: Arc<AppCore>, _params: Empty| async move {
            Ok::<Value, ApiError>(core.system_health())
        },
    );
    router.register_typed::<Empty, Value, _, _>(
        "system.snapshot",
        "Safe observable state (never includes secrets)",
        false,
        |core: Arc<AppCore>, _params: Empty| async move {
            // Snapshot fans out over SQLite plus in-memory services.
            let snapshot =
                crate::modules::blocking_task("system.snapshot", move || core.system_snapshot())
                    .await?;
            Ok::<Value, ApiError>(snapshot)
        },
    );
    router.register_typed::<Empty, DoctorReport, _, _>(
        "system.doctor",
        "Structured diagnostics: storage, database, plugins, live, processors",
        false,
        |core: Arc<AppCore>, _params: Empty| async move {
            // Filesystem probes plus database checks stay off Tokio workers.
            let report =
                crate::modules::blocking_task("system.doctor", move || core.system_doctor())
                    .await?;
            Ok::<DoctorReport, ApiError>(report)
        },
    );
    router.register_typed::<Empty, ShutdownResult, _, _>(
        "system.shutdown",
        "Stops live, plugin polling, and plugin runtimes",
        true,
        |core: Arc<AppCore>, _params: Empty| async move {
            core.shutdown().await;
            Ok::<ShutdownResult, ApiError>(ShutdownResult {
                ok: true,
                message: "shutdown started".to_owned(),
            })
        },
    );
    router.register_typed::<Empty, InputAccessResult, _, _>(
        "system.requestInputAccess",
        "Probe raw-input access; install the seat rule via one polkit prompt when blocked",
        true,
        |core: Arc<AppCore>, _params: Empty| async move {
            if cfg!(target_os = "android") {
                return Err(ApiError::capability_unavailable(
                    "global input access has no Android backend",
                ));
            }
            // Subprocesses (polkit prompt) stay off Tokio workers.
            let outcome = crate::modules::blocking_task("system.requestInputAccess", move || {
                core.request_input_access()
            })
            .await?;
            Ok::<InputAccessResult, ApiError>(outcome)
        },
    );
    // Back-compat alias used by older automation clients.
    router.register_typed::<Empty, OkResult, _, _>(
        "system.ping",
        "Liveness probe (always { ok: true })",
        false,
        |_core: Arc<AppCore>, _params: Empty| async move {
            Ok::<OkResult, ApiError>(OkResult::ok())
        },
    );
    // WebView anchor downloads never reach the download signal:
    // the navigation policy cancels the `blob:` URL first. Exports
    // therefore travel over IPC and the host writes the file.
    router.register_typed::<SaveFileParams, SaveFileResult, _, _>(
        "system.saveFile",
        "Writes one text file into the user's Downloads folder",
        true,
        |_core: Arc<AppCore>, params: SaveFileParams| async move {
            let name = sanitize_filename(&params.filename)
                .ok_or_else(|| ApiError::invalid_params("filename must be a plain file name"))?;
            if params.content.len() > MAX_SAVE_FILE_BYTES {
                return Err(ApiError::too_large());
            }
            let content = params.content;
            let path = crate::modules::blocking_task("system.saveFile", move || {
                write_user_file(&name, &content)
            })
            .await?
            .map_err(|error| ApiError::internal(format!("could not write file: {error}")))?;
            Ok::<SaveFileResult, ApiError>(SaveFileResult {
                ok: true,
                path: path.display().to_string(),
            })
        },
    );
    // The WebView cannot open the file manager. Only files that live
    // directly inside the user's Downloads folder may be revealed: the
    // export RPC writes there, and the restriction keeps the WebView
    // from probing arbitrary host paths.
    router.register_typed::<RevealFileParams, RevealFileResult, _, _>(
        "system.revealFile",
        "Opens the file manager at one file inside the user's Downloads folder",
        true,
        |_core: Arc<AppCore>, params: RevealFileParams| async move {
            let raw = params.path;
            let path =
                crate::modules::blocking_task("system.revealFile", move || reveal_user_file(&raw))
                    .await?
                    .map_err(|error| {
                        ApiError::invalid_params(format!("cannot reveal file: {error}"))
                    })?;
            let _ = path;
            Ok::<RevealFileResult, ApiError>(RevealFileResult { ok: true })
        },
    );
}

/// Accepts only a plain file name: the final path component with
/// no separators, traversal, or control characters, and a bounded
/// length. The RPC is reachable from the WebView, so the name
/// never decides where the file lands — it always lands in the
/// user's Downloads folder.
fn sanitize_filename(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > 128 {
        return None;
    }
    let name = Path::new(trimmed).file_name()?.to_str()?;
    if name.is_empty() || name == "." || name == ".." {
        return None;
    }
    Some(name.to_owned())
}

/// The user's Downloads folder without external crates:
/// `XDG_DOWNLOAD_DIR` on Linux (xdg-user-dirs), the platform
/// default otherwise.
fn download_directory() -> PathBuf {
    if cfg!(target_os = "windows") {
        env::var_os("USERPROFILE")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."))
            .join("Downloads")
    } else {
        env::var_os("XDG_DOWNLOAD_DIR")
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                env::var_os("HOME")
                    .map(PathBuf::from)
                    .unwrap_or_else(|| PathBuf::from("."))
                    .join("Downloads")
            })
    }
}

fn write_user_file(name: &str, content: &str) -> io::Result<PathBuf> {
    let directory = download_directory();
    fs::create_dir_all(&directory)?;
    let path = directory.join(name);
    fs::write(&path, content)?;
    Ok(path)
}

/// Opens the platform file manager with `raw` selected, restricted to
/// files directly inside the user's Downloads folder. The path is
/// canonicalized before the comparison so `..` segments and symlinked
/// parents cannot escape the folder.
fn reveal_user_file(raw: &str) -> io::Result<PathBuf> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > 4096 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "empty or oversized path",
        ));
    }
    let target = Path::new(trimmed);
    if !target.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "not an existing file",
        ));
    }
    let canonical = target.canonicalize()?;
    let downloads = download_directory().canonicalize()?;
    if canonical.parent() != Some(downloads.as_path()) {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "only files inside the Downloads folder can be revealed",
        ));
    }
    spawn_reveal(&canonical)?;
    Ok(canonical)
}

#[cfg(target_os = "windows")]
fn spawn_reveal(path: &Path) -> io::Result<()> {
    std::process::Command::new("explorer")
        .arg(format!("/select,{}", path.display()))
        .spawn()?;
    Ok(())
}

#[cfg(target_os = "macos")]
fn spawn_reveal(path: &Path) -> io::Result<()> {
    std::process::Command::new("open")
        .arg("-R")
        .arg(path)
        .spawn()?;
    Ok(())
}

#[cfg(all(unix, not(target_os = "macos")))]
fn spawn_reveal(path: &Path) -> io::Result<()> {
    // xdg-open cannot select a file, so the containing folder opens
    // instead; it is the same folder for every export anyway.
    let folder = path.parent().unwrap_or(path);
    std::process::Command::new("xdg-open").arg(folder).spawn()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reveal_rejects_paths_outside_downloads() {
        // Existing files outside the Downloads folder never reach the
        // file-manager spawn.
        assert!(reveal_user_file("/etc/passwd").is_err());
    }

    #[test]
    fn reveal_rejects_traversal_and_missing_files() {
        let downloads = download_directory();
        let escape = downloads.join("..").join("passwd").display().to_string();
        assert!(reveal_user_file(&escape).is_err());
        let missing = downloads.join("definitely-missing-export.tikprofile.json");
        assert!(reveal_user_file(&missing.display().to_string()).is_err());
    }

    #[test]
    fn reveal_rejects_empty_and_oversized_paths() {
        assert!(reveal_user_file("   ").is_err());
        assert!(reveal_user_file(&"x".repeat(4097)).is_err());
    }
}
