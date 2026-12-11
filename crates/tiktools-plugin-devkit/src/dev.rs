use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use serde_json::json;
use tiktools_plugin_package::PackageArchive;

use crate::{
    args::{print_json, Args, CommandResult},
    pack_cmd::pack_directory,
    validate::{load_manifest, manifest_path},
};

const USAGE: &str = "\
tiktools-plugin dev stage [dir] --into <dev-plugins-dir> [--entry <built-entry>]
tiktools-plugin dev compile-artifacts [dir] --staged <staged-plugin-dir>
tiktools-plugin dev watch [dir] --into <dev-plugins-dir> [--interval-ms 1000] [--once]";
// Bump together with scripts/lib/devkit.ts when the artifact command or its
// output becomes incompatible with the checkout's development host.
const ARTIFACT_PROTOCOL_VERSION: u32 = 1;
const IGNORED: [&str; 6] = [
    "target",
    "node_modules",
    "dist",
    "dist-plugin",
    ".git",
    "ui/dist",
];

pub(crate) fn run(raw: &[String]) -> CommandResult {
    let Some((verb, rest)) = raw.split_first() else {
        println!("{USAGE}");
        return Ok(());
    };
    if verb == "artifact-protocol" && rest.is_empty() {
        println!("{ARTIFACT_PROTOCOL_VERSION}");
        return Ok(());
    }
    let args = Args::parse(rest);
    let manifest = manifest_path(args.positional(0));
    match verb.as_str() {
        "stage" => {
            let into = PathBuf::from(args.required("--into", USAGE)?);
            let staged = stage(&manifest, &into, args.path("--entry"))?;
            print_json(&json!({ "staged": staged.display().to_string() }));
            Ok(())
        }
        "compile-artifacts" => {
            let staged = PathBuf::from(args.required("--staged", USAGE)?);
            compile_artifacts_command(&manifest, &staged)?;
            print_json(&json!({ "compiled": staged.display().to_string() }));
            Ok(())
        }
        "watch" => {
            let into = PathBuf::from(args.required("--into", USAGE)?);
            watch(&manifest, &into, &args)
        }
        other => Err(format!("unknown dev verb `{other}`\n{USAGE}").into()),
    }
}

fn compile_artifacts_command(
    manifest: &Path,
    staged: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let plugin = load_manifest(manifest)?;
    if !staged.join("plugin.json").is_file() {
        return Err(format!(
            "staged plugin directory `{}` has no plugin.json; copy the package before compiling artifacts",
            staged.display()
        )
        .into());
    }
    compile_dev_artifacts(&plugin.id, staged);
    Ok(())
}

pub(crate) fn stage(
    manifest: &Path,
    into: &Path,
    entry: Option<PathBuf>,
) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let plugin = load_manifest(manifest)?;
    let scratch = into.join(format!(".devkit-{}-{}", std::process::id(), unique()));
    let packed = pack_directory(manifest, entry, &scratch, None);
    let result = packed.and_then(|output| {
        let extract = scratch.join("extract");
        fs::create_dir_all(&extract)?;
        let extracted = PackageArchive::open(&output.path)?.extract(&extract)?;
        let destination = into.join(&plugin.id);
        if destination.exists() {
            fs::remove_dir_all(&destination)?;
        }
        fs::rename(&extracted.root, &destination)?;
        // `.devcache` is generated output, never package content: compilation
        // wipes and rewrites it, so a package shipping files inside it would
        // silently lose them. Reject the stage instead of reporting success
        // over a plugin the host cannot load.
        let reserved = destination.join(DEV_CACHE_DIRECTORY);
        if reserved.exists() && fs::read_dir(&reserved)?.next().is_some() {
            fs::remove_dir_all(&destination)?;
            return Err(format!(
                "package ships files inside reserved directory `{DEV_CACHE_DIRECTORY}`;                  that directory is generated output and cannot be package content"
            )
            .into());
        }
        // Development plugins never pass through the installer, so nothing
        // would compile their dynamic styles and .vue components — staged
        // artifacts must land in the same store cache the asset server reads,
        // or the staged UI imports modules that do not exist.
        compile_dev_artifacts(&plugin.id, &destination);
        Ok(destination)
    });
    let _ = fs::remove_dir_all(&scratch);
    result
}

fn watch(manifest: &Path, into: &Path, args: &Args) -> CommandResult {
    let directory = manifest
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));
    let interval = Duration::from_millis(
        args.flag("--interval-ms")
            .and_then(|value| value.parse().ok())
            .unwrap_or(1000),
    );
    let mut last = None;
    loop {
        let stamp = newest_source(&directory)?;
        if last != Some(stamp) {
            last = Some(stamp);
            match rebuild(&directory).and_then(|()| stage(manifest, into, None)) {
                Ok(staged) => {
                    print_json(&json!({ "staged": staged.display().to_string(), "at": unique() }))
                }
                Err(error) => eprintln!("rebuild failed: {error}"),
            }
            if args.has("--once") {
                return Ok(());
            }
        }
        std::thread::sleep(interval);
    }
}

fn rebuild(directory: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let mut command = if directory.join("Cargo.toml").is_file() {
        let mut command = Command::new("cargo");
        command.arg("build");
        command
    } else if directory.join("package.json").is_file() {
        let mut command = Command::new("bun");
        command.args(["run", "build"]);
        command
    } else {
        return Ok(());
    };
    let status = command.current_dir(directory).status()?;
    if !status.success() {
        return Err(format!("build exited with {status}").into());
    }
    let manifest = load_manifest(&directory.join("plugin.json"))?;
    if directory.join("Cargo.toml").is_file() && !directory.join(&manifest.entry).is_file() {
        let built = directory
            .join("target/debug")
            .join(Path::new(&manifest.entry).file_name().unwrap_or_default());
        for candidate in [built.clone(), built.with_extension("exe")] {
            if candidate.is_file() {
                let destination = directory.join(&manifest.entry);
                if let Some(parent) = destination.parent() {
                    fs::create_dir_all(parent)?;
                }
                fs::copy(&candidate, destination)?;
                break;
            }
        }
    }
    Ok(())
}

fn newest_source(directory: &Path) -> Result<u128, std::io::Error> {
    let mut newest = 0;
    let mut pending = vec![directory.to_path_buf()];
    while let Some(current) = pending.pop() {
        for entry in fs::read_dir(&current)? {
            let entry = entry?;
            let path = entry.path();
            let relative = path
                .strip_prefix(directory)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            if IGNORED.iter().any(|ignored| relative == *ignored) {
                continue;
            }
            let metadata = entry.metadata()?;
            if metadata.is_dir() {
                pending.push(path);
            } else if let Ok(modified) = metadata.modified() {
                let stamp = modified
                    .duration_since(UNIX_EPOCH)
                    .map(|duration| duration.as_millis())
                    .unwrap_or_default();
                newest = newest.max(stamp);
            }
        }
    }
    Ok(newest)
}

fn unique() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or_default()
}

/// Directory inside a staged development plugin holding its compiled
/// dynamic artifacts. Mirrors what the host reads for development plugins.
pub(crate) const DEV_CACHE_DIRECTORY: &str = ".devcache";

/// Compiles a staged plugin's dynamic artifacts into the store cache using
/// the same resolution as the running app (`paths.rs`): the store override
/// wins, then the home override, then the platform data root. Compilation
/// failures degrade to warnings exactly like install-time compilation — the
/// staged plugin still loads, only its dynamic artifacts are missing.
fn compile_dev_artifacts(plugin_id: &str, directory: &Path) {
    use tiktools_plugin_artifact_compiler::{compile_plugin_sfcs_into, compile_plugin_styles_into};
    // Development artifacts live inside the plugin directory itself: they
    // must travel with the package regardless of how the host resolves its
    // store (TIKTOOLS_HOME differs between the dev CLI and the app), and
    // they must never collide with the installed plugin's store cache when
    // both copies share the id.
    let cache = directory.join(DEV_CACHE_DIRECTORY);
    compile_plugin_styles_into(&cache, plugin_id, directory);
    compile_plugin_sfcs_into(&cache, plugin_id, directory);
}
