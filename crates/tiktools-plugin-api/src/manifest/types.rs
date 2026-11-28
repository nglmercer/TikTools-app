use std::fmt;

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Deadline, in milliseconds, for one plugin action call when the action
/// declares none (30 s).
pub const DEFAULT_PLUGIN_ACTION_TIMEOUT_MS: u64 = 30_000;
/// Largest deadline, in milliseconds, an action may request (180 s).
pub const MAX_PLUGIN_ACTION_TIMEOUT_MS: u64 = 180_000;

/// Upper bound for one declarative plugin action's HTTP request budget.
///
/// Slow local synthesis (Qwen3-GGUF voice cloning) can legitimately exceed the
/// generic automation-node ceiling, so plugin-declared action requests get a
/// separate, larger cap. This is *not* the generic automation HTTP action cap:
/// user-authored workflow `action.http` nodes stay clamped lower
/// (`MAX_HTTP_AUTOMATION_TIMEOUT_MS` in `tiktools-core`), so unrelated actions
/// never silently inherit a multi-minute deadline.
pub const MAX_DECLARATIVE_HTTP_TIMEOUT_MS: u64 = 180_000;

/// Default deadline for one pre-filter processor call. Processors run on the
/// live-message hot path and fail open, so the default stays far below the
/// action timeout. Tune after benchmarking local processor latency.
pub const DEFAULT_PLUGIN_PROCESSOR_TIMEOUT_MS: u64 = 250;
/// Upper bound for a manifest-declared processor `timeoutMs`. Live enrichment
/// must never wait seconds for one chat event.
pub const MAX_PLUGIN_PROCESSOR_TIMEOUT_MS: u64 = 5_000;

/// How a plugin's code runs, serialized in lowercase as the manifest
/// `runtime` (`napi-vm` for [`PluginRuntimeKind::NapiVm`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Ord, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PluginRuntimeKind {
    /// In-process dynamic library speaking the C ABI in [`crate::abi`].
    Native,
    /// WebAssembly module run in a host sandbox. Not available unless the
    /// host adds the runtime (see [`crate::HostCompat::with_runtime`]).
    Wasm,
    /// Separate executable speaking length-framed JSON over its pipes (see
    /// [`crate::protocol`]).
    Process,
    /// Host-interpreted declarative package (schema v3): HTTP actions,
    /// option sources, templates, and pages with no executable entry.
    Declarative,
    /// TypeScript-first plugin compiled to JavaScript and executed by the
    /// host's embedded QuickJS runtime (the serialized `napi-vm` name is kept
    /// for manifest compatibility). Guest code is sandboxed by the VM with
    /// deny-by-default capabilities; explicitly allowlisted `.node` addons
    /// are trusted native code, not sandboxed.
    #[serde(rename = "napi-vm")]
    NapiVm,
}

/// Runtime boundary semantics used for host policy and documentation. This
/// is intentionally separate from the serialized `trust` field so schema v2
/// values remain compatible while process isolation is not mislabeled as a
/// sandbox.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PluginSecurityModel {
    /// Runs with host privileges and no execution boundary.
    Trusted,
    /// Runs in a separate OS process, with its OS permissions outside the
    /// protocol's control.
    Isolated,
    /// Runs inside an interpreter or VM that denies capabilities by default.
    Sandboxed,
}

impl PluginRuntimeKind {
    /// Parses a manifest `runtime` string; `None` for unknown names.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "native" => Some(Self::Native),
            "wasm" => Some(Self::Wasm),
            "process" => Some(Self::Process),
            "declarative" => Some(Self::Declarative),
            "napi-vm" => Some(Self::NapiVm),
            _ => None,
        }
    }

    /// The execution boundary this runtime provides: native and declarative
    /// packages are trusted, processes isolated, wasm and napi-vm sandboxed.
    pub const fn security_model(self) -> PluginSecurityModel {
        match self {
            // Declarative packages ship data, not code: the host interprets
            // every HTTP call, template, and page through its own policy, so
            // no execution boundary applies.
            Self::Native | Self::Declarative => PluginSecurityModel::Trusted,
            Self::Process => PluginSecurityModel::Isolated,
            // napi-vm guest JavaScript runs inside the interpreter with
            // deny-by-default capabilities. Explicitly allowlisted `.node`
            // addons escape this boundary and are trusted native code.
            Self::Wasm | Self::NapiVm => PluginSecurityModel::Sandboxed,
        }
    }
}

/// Manifest `trust` label. It is descriptive metadata kept for schema v2
/// compatibility; [`PluginRuntimeKind::security_model`] describes the real
/// runtime boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum PluginTrust {
    /// Trusted in-process native code, or a process executable whose OS
    /// permissions remain outside TikTools' protocol policy.
    #[default]
    Trusted,
    /// A runtime that supplies an actual execution sandbox, currently the
    /// intended label for WASM. WASI grants still depend on host policy.
    Sandboxed,
    /// Declarative package metadata; this value is not an OS sandbox by
    /// itself and is preserved for manifest compatibility.
    Untrusted,
}

impl PluginTrust {
    /// Returns the schema-v2 compatibility default for a runtime when a
    /// manifest omits `trust`. The separate `security_model()` API describes
    /// the actual runtime boundary; this value preserves the old manifest
    /// interpretation until a deliberate schema revision changes it.
    pub const fn default_for_runtime(runtime: PluginRuntimeKind) -> Self {
        match runtime {
            PluginRuntimeKind::Native => Self::Trusted,
            PluginRuntimeKind::Wasm | PluginRuntimeKind::Process | PluginRuntimeKind::NapiVm => {
                Self::Sandboxed
            }
            PluginRuntimeKind::Declarative => Self::Untrusted,
        }
    }
}

/// One bundled native package a `napi-vm` plugin may load a `.node`
/// binary from. `package` is the bare specifier guests require
/// (`rdev-node`); `root` is the package directory relative to the plugin
/// root (`node_modules/rdev-node`).
///
/// There is deliberately no per-target artifact map and no manifest hash:
/// the host selects the exact binary for its own platform from the
/// package root at load, and napi-vm allowlists and pins that one file
/// internally.
///
/// Native addons are trusted code with host process privileges, never
/// sandboxed. This declaration is the authorization boundary: only the
/// selected binary loads, and every other `.node` file is refused.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NativeAddonDeclaration {
    /// Bare module name guests `require` (for example `rdev-node`).
    pub package: String,
    /// Package directory relative to the plugin root (for example
    /// `node_modules/rdev-node`).
    pub root: String,
}

/// Where a `napi-vm` plugin's native library comes from. `npm` is the
/// default: the pinned tarball is fetched from the registry, its
/// integrity verified, and the package extracted. `github` fetches the
/// pinned release assets (`index.js`, `index.d.ts`, plus the target's
/// `.node`) from a repository's releases page instead.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NativeLibProvider {
    /// Fetch the pinned tarball from the npm registry.
    Npm,
    /// Fetch the pinned release assets from a GitHub repository.
    Github,
}

/// One declarative native-library dependency of a `napi-vm` plugin.
/// Unlike `nativeAddons` (the load-time authorization boundary), this is
/// install-time configuration: it tells the staging tool and the plugin
/// installer where to fetch the package bytes from. `version` is always
/// an exact pin, never a range; the lockfile carries the verified
/// content hashes.
///
/// `provider` defaults to `npm`. A `github` entry additionally names
/// the `repo` (`owner/name`), the release `tag`, and the napi `binary`
/// stem (`node-rdev`) used to build per-target asset names; those keys
/// are rejected on `npm` entries so a half-migrated declaration fails
/// instead of silently fetching from the wrong source.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NativeLibDeclaration {
    /// Package name, validated like [`NativeAddonDeclaration::package`].
    pub package: String,
    /// Exact version pin (no ranges); see [`is_valid_native_lib_version`](super::is_valid_native_lib_version).
    pub version: String,
    /// Where the package bytes come from; `npm` when the manifest omits it.
    pub provider: NativeLibProvider,
    /// `owner/name` repository slug; only valid for `github`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repo: Option<String>,
    /// Release tag to download from; only valid for `github`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    /// napi binary stem (`node-rdev`) used to build per-target asset names;
    /// only valid for `github`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub binary: Option<String>,
}

/// No structural equality: the typed `ui` fragment carries float bounds and
/// free-form JSON configs for which bit-equality is meaningless. Callers
/// compare identity (`id`) or individual fields instead.
#[derive(Debug, Clone, Serialize)]
pub struct PluginManifest {
    /// Manifest `schemaVersion`: 2 or 3. Declarative blocks (`http`,
    /// `templates`, `pages`, `guides`, `ui`) are honoured only on 3.
    pub schema_version: u32,
    /// Plugin id, unique per install; see [`is_valid_plugin_id`](super::is_valid_plugin_id).
    pub id: String,
    /// Display name, non-empty and at most 256 bytes.
    pub name: String,
    /// The plugin's own version string, at most 128 bytes and no whitespace;
    /// [`PluginManifest::semver`] parses it when it is valid semver.
    pub version: String,
    /// Short description, at most 4096 bytes.
    pub description: Option<String>,
    /// How the plugin executes.
    pub runtime: PluginRuntimeKind,
    /// Package-relative path of the executable, library, module or script the
    /// runtime starts. Empty only for declarative plugins.
    pub entry: String,
    /// Declared trust label; defaults per runtime when the manifest omits it.
    pub trust: PluginTrust,
    /// Host APIs the plugin declares it uses (see [`crate::capabilities`]);
    /// wildcards such as `audio.*` are allowed.
    pub capabilities: Vec<String>,
    /// Sensitive authorizations the plugin asks for, matched like capabilities.
    pub permissions: Vec<String>,
    /// `protocolVersion` the plugin speaks; defaults to the host's current one
    /// and must be non-zero.
    pub protocol_version: u32,
    /// `abiVersion` of a native plugin's C ABI; checked only for the `native`
    /// runtime.
    pub abi_version: Option<u32>,
    /// Targets the package was built for; empty means any.
    pub targets: Vec<String>,
    /// JSON action descriptors exposed by the plugin, if any.
    pub action_types: Vec<Value>,
    /// CLI command contributions. Each entry maps a stable command id to an
    /// action type declared in `action_types`, with the description the CLI
    /// prints in `plugin commands`. Ownership/invocation stay host-side.
    #[serde(rename = "cliCommands")]
    pub cli_commands: Vec<Value>,
    /// Capability providers this plugin implements, as `{capability, actionType}`.
    /// The host routes a capability such as `audio.play` to the named action of an
    /// installed, enabled plugin. Entries are validated when the manifest is parsed.
    #[serde(rename = "capabilityProviders")]
    pub capability_providers: Vec<Value>,
    /// JSON event-type descriptors a plugin can publish (hotkeys, timers).
    /// Entries are validated when the host merges its catalog; the raw list
    /// is kept here so discovery never fails on a single bad entry.
    pub event_types: Vec<Value>,
    /// Stable domain topics this plugin wants to observe through the generic
    /// `events.subscribe` capability.  Patterns are `*`, an exact topic, or
    /// a namespace wildcard such as `live.*`.
    #[serde(rename = "eventSubscriptions")]
    pub event_subscriptions: Vec<String>,
    /// JSON processor descriptors a plugin offers for pre-filter event
    /// enrichment. Like `event_types`, entries are validated when the host
    /// builds its processor catalog; the raw list is kept here so discovery
    /// never fails on a single bad entry.
    pub processor_types: Vec<Value>,
    /// Autocomplete contributions a plugin offers for the automation editor
    /// (owned `event.intel.*` namespaces plus extra suggestion fields).
    /// Kept raw like `event_types`; the host validates each entry against
    /// the plugin's own namespace when it merges the behavior snapshot.
    pub autocomplete: Vec<Value>,
    /// Optional host-registry icon name (`keyboard`, `voice`, ...). The host
    /// only renders names from its own icon registry and falls back to a
    /// heuristic icon otherwise. Plugins can only name icons, never supply SVG.
    pub icon: Option<String>,
    /// Short discovery tags rendered as chips on the plugin card (`tts`,
    /// `chat`). Sanitized at parse; invalid entries are dropped, never fatal.
    pub tags: Vec<String>,
    /// Optional long-form description rendered as safe markdown-lite in the
    /// Details panel. Snippets fall back to `description` when this is absent.
    pub long_description: Option<String>,
    /// Host-rendered settings schema, kept as data and never executed.
    pub settings_schema: Option<Value>,
    /// Presentation hints for the settings form, kept as data and never
    /// executed.
    pub settings_ui_hints: Option<Value>,
    /// Declarative HTTP integration (schema v3 only): base URL, auth, and
    /// health probe shared by the plugin's HTTP actions and option sources.
    pub http: Option<Value>,
    /// Declarative automation templates (schema v3 only). Entries are kept
    /// raw like `event_types`; the host validates each one when it merges
    /// the catalog so discovery never fails on a single bad entry.
    pub templates: Vec<Value>,
    /// Declarative configuration pages (schema v3 only), validated at merge
    /// like `templates`.
    pub pages: Vec<Value>,
    /// Declarative guided-help contributions (schema v3 only), validated at
    /// merge against the action types declared by this same manifest.
    pub guides: Vec<Value>,
    /// Typed plugin UI manifest (schema v3 only): declarative page bodies
    /// or a webview entry. Parsed and validated at discovery, unlike the
    /// raw `pages` compatibility input converted by the host frontend.
    pub ui: Option<crate::ui::PluginUiManifest>,
    /// Translation catalog this plugin contributes, `{ locale: { key: text } }`.
    /// Every key is namespaced under the plugin id (`<id>.…`) at parse time,
    /// so a plugin can never overwrite host or other-plugin messages. The
    /// host merges these into the behavior snapshot's `translations` while
    /// the plugin is installed, enabled and available; the frontend resolves
    /// them through the same `i18key` references the descriptors already carry.
    pub translations:
        std::collections::BTreeMap<String, std::collections::BTreeMap<String, String>>,
    /// Bundled native (`.node`) packages a `napi-vm` plugin may load. Empty
    /// for every other runtime and for pure-JavaScript plugins: with no
    /// declaration the guest stays inside the pure-Rust VM.
    #[serde(rename = "nativeAddons")]
    pub native_addons: Vec<NativeAddonDeclaration>,
    /// Declarative native-library sources a `napi-vm` plugin's packages
    /// are fetched from at install/stage time. Empty for every other
    /// runtime and for manually staged packages: with no declaration the
    /// host loads whatever the package roots already contain.
    #[serde(rename = "nativeLibs")]
    pub native_libs: Vec<NativeLibDeclaration>,
    /// Publisher, license, engine range, dependencies and other package
    /// metadata.
    pub metadata: super::metadata::PackageMetadata,
}
impl fmt::Display for PluginRuntimeKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Native => "native",
            Self::Wasm => "wasm",
            Self::Process => "process",
            Self::Declarative => "declarative",
            Self::NapiVm => "napi-vm",
        })
    }
}

impl PluginManifest {
    /// The action type this plugin declares as the provider of `capability`.
    pub fn capability_provider(&self, capability: &str) -> Option<&str> {
        self.capability_providers.iter().find_map(|entry| {
            let object = entry.as_object()?;
            (object.get("capability")?.as_str()? == capability)
                .then(|| object.get("actionType")?.as_str())
                .flatten()
        })
    }
}
