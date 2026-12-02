//! Runtime-neutral contracts shared by the host and installable plugins.
//!
//! This crate deliberately does not depend on the desktop, database, Tokio, or
//! TikTok crates. Plugin authors can use it without compiling TikTools itself.

#![warn(missing_docs)]

pub mod abi;
pub mod capabilities;
pub mod compat;
pub mod decision;
pub mod events;
pub mod intel;
pub mod manifest;
pub mod media;
pub mod protocol;
pub mod sync;
pub mod text;
pub mod ui;

pub use abi::{PluginBuffer, PluginInit, PluginStatus, TikToolsPluginApi};
pub use capabilities::{CapabilityId, CapabilitySet, PermissionSet};
pub use compat::{CompatRequirements, HostCompat, Incompatibility};
pub use decision::{
    canonical_event_decision, DecisionAction, DecisionActor, DecisionError, DecisionPolicyRef,
    DecisionStatus, DecisionTarget, EventDecision, EVENT_DECISION_SCHEMA_VERSION,
};
pub use events::{event_subscription_matches, DomainEventEnvelope};
pub use intel::{
    canonical_stable_comment, canonical_stable_user, EventIntel, IntelComment, IntelComposition,
    IntelError, IntelHandle, IntelLanguage, IntelLanguageCandidate, IntelNickname,
    IntelObfuscation, IntelProcessing, IntelPronunciation, IntelRebus, IntelSpam, IntelTts,
    IntelUnicode, IntelUser,
};
pub use manifest::{
    NativeAddonDeclaration, NativeLibDeclaration, NativeLibProvider, PackageMetadata, PluginAuthor,
    PluginManifest, PluginProcessorDescriptor, PluginRuntimeKind, PluginSecurityModel, PluginTrust,
    ProcessorFailureMode, ProcessorInputDescriptor, ProcessorStage,
};
pub use media::{
    AudioOverlap, AudioPlayOptions, AudioPlaybackResult, MediaDirectoryRef, MediaFileRef,
    MediaKind, MediaPickerMode, MediaPickerOptions, MediaSelection, AUDIO_PLAY_INTENT,
    CAPABILITY_AUDIO_PLAY, CAPABILITY_MEDIA_PICK, CAPABILITY_MEDIA_READ, MEDIA_REFERENCE_VERSION,
};
pub use protocol::{
    read_frame, write_frame, CapabilityRequest, CapabilityResponse, FrameError, HostCallRequest,
    PluginFrame, PluginRequest, PluginResponse, MAX_FRAME_BYTES, METHOD_CALL,
    METHOD_CAPABILITY_REQUEST, METHOD_CAPABILITY_RESPONSE, METHOD_HOST_CALL,
};
pub use text::{
    compose_text, resolve_comment_tts, resolve_nickname_tts, resolve_text, strip_emoji,
    ResolvedText, TextComposition, TextResolutionSpec,
};

/// Version of the C ABI between the host and a native (`runtime: "native"`)
/// plugin library. A plugin's [`TikToolsPluginApi::abi_version`] and a native
/// manifest's `abiVersion` must equal this exactly: the table layout and call
/// conventions are not negotiated, so any breaking change bumps it and
/// older native plugins are rejected as incompatible.
pub const TIKTOOLS_PLUGIN_ABI_VERSION: u32 = 1;
/// Version of the JSON message protocol (`protocolVersion`) spoken between the
/// host and process, native and sandboxed plugins. Manifests and every
/// [`PluginRequest`]/[`PluginResponse`] carry it, and the host refuses a
/// plugin whose value differs.
pub const TIKTOOLS_PLUGIN_PROTOCOL_VERSION: u32 = 1;
/// Semantic version of the host API surface offered to plugins (capability
/// and `host.call` operations). Informational: the host does not currently
/// compare it with manifests, which gate on `engines.tiktools` instead.
pub const TIKTOOLS_HOST_API_VERSION: &str = "1.0.0";
/// Semantic version of the plugin UI API surface (declarative pages and the
/// webview broker). Informational: the enforced UI contract version is
/// [`ui::PLUGIN_UI_VERSION`], checked through the manifest's `ui.apiVersion`.
pub const TIKTOOLS_UI_API_VERSION: &str = "1.0.0";
