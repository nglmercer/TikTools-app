//! Names, typed identifiers, and matching helpers for host capabilities.

use std::{fmt, ops::Deref};

use crate::manifest::PluginManifest;

/// A capability identifier that preserves unknown extension capabilities.
///
/// The wire format remains a string. This wrapper keeps string comparisons at
/// capability boundaries while allowing future plugins to declare their own
/// names without changing this crate.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Ord, PartialOrd)]
pub struct CapabilityId(String);

impl CapabilityId {
    /// Wraps a capability name verbatim. No validation or normalisation is
    /// applied, so unknown names survive a round trip.
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    /// The capability name exactly as declared (for example `audio.play`).
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<String> for CapabilityId {
    fn from(value: String) -> Self {
        Self::new(value)
    }
}

impl From<&str> for CapabilityId {
    fn from(value: &str) -> Self {
        Self::new(value)
    }
}

impl Deref for CapabilityId {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        self.as_str()
    }
}

impl fmt::Display for CapabilityId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// A runtime-neutral set of declared capabilities. Unknown names are kept.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CapabilitySet(Vec<CapabilityId>);

impl CapabilitySet {
    /// Builds a set from typed identifiers, sorted and de-duplicated.
    pub fn new(values: impl IntoIterator<Item = CapabilityId>) -> Self {
        Self::from_strings(values.into_iter().map(|value| value.0))
    }

    /// Builds a set from raw manifest strings, sorted and de-duplicated. Unknown
    /// names are kept so future capabilities pass through unchanged.
    pub fn from_strings(values: impl IntoIterator<Item = String>) -> Self {
        let mut values = values
            .into_iter()
            .map(CapabilityId::new)
            .collect::<Vec<_>>();
        values.sort();
        values.dedup();
        Self(values)
    }

    /// True when any declared entry covers `requested`, honouring `*` and
    /// `namespace.*` wildcards (see [`capability_matches`]).
    pub fn contains(&self, requested: &str) -> bool {
        self.0
            .iter()
            .any(|declared| capability_matches(declared.as_str(), requested))
    }

    /// Iterates the declared entries in sorted order.
    pub fn iter(&self) -> impl Iterator<Item = &CapabilityId> {
        self.0.iter()
    }
}

/// Permissions are deliberately a separate type from capabilities. A
/// capability names an API; a permission represents the authorization needed
/// for sensitive use of that API.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PermissionSet(Vec<CapabilityId>);

impl PermissionSet {
    /// Builds a set from raw manifest strings, sorted and de-duplicated.
    pub fn from_strings(values: impl IntoIterator<Item = String>) -> Self {
        let mut values = values
            .into_iter()
            .map(CapabilityId::new)
            .collect::<Vec<_>>();
        values.sort();
        values.dedup();
        Self(values)
    }

    /// True when any declared permission covers `requested`, honouring `*` and
    /// `namespace.*` wildcards (see [`capability_matches`]).
    pub fn contains(&self, requested: &str) -> bool {
        self.0
            .iter()
            .any(|declared| capability_matches(declared.as_str(), requested))
    }

    /// Iterates the declared permissions in sorted order.
    pub fn iter(&self) -> impl Iterator<Item = &CapabilityId> {
        self.0.iter()
    }
}

/// Capability for outbound HTTP requests made through the host (declarative
/// `http` actions and option sources). The host performs the request under
/// its own network policy; the plugin never opens the socket.
pub const HTTP: &str = "http";
/// Umbrella audio capability. Specific operations use narrower names such as
/// [`AUDIO_PLAY`]; a plugin may declare `audio.*` to cover them all.
pub const AUDIO: &str = "audio";
/// Capability to play a referenced audio file, and the name under which an
/// audio provider plugin registers itself in `capabilityProviders`.
pub const AUDIO_PLAY: &str = "audio.play";
/// Permission (not a capability) that authorizes actually emitting sound on
/// the host's output device. Checked in addition to [`AUDIO_PLAY`].
pub const AUDIO_OUTPUT_PERMISSION: &str = "audio.output";
/// Capability to ask the user to pick a media file or directory through the
/// host's picker.
pub const MEDIA_PICK: &str = "media.pick";
/// Capability to read the bytes or metadata of a referenced media file
/// through the host broker.
pub const MEDIA_READ: &str = "media.read";
/// Capability to request text-to-speech synthesis from the host.
pub const TTS: &str = "tts";
/// Capability to read viewer point balances.
pub const POINTS_READ: &str = "points.read";
/// Capability to change viewer point balances (grant or spend points).
pub const POINTS_WRITE: &str = "points.write";
/// Capability to use the plugin's own persistent key-value storage.
pub const STORAGE: &str = "storage";
/// Lets a plugin publish its own declared event types (hotkeys, timers).
pub const EVENTS_PUBLISH: &str = "events.publish";
/// Lets a plugin receive serialized host `DomainEvent` envelopes.
pub const EVENTS_SUBSCRIBE: &str = "events.subscribe";
/// Lets a plugin act as a live-platform source. The plugin still cannot
/// publish `live.*` directly; the host validates its bounded ingestion
/// batches and stamps platform, session, identity, timing and authority.
pub const LIVE_INGEST: &str = "live.ingest";
/// Lets a plugin enrich existing host events before automation filters run.
/// The host checks this before sending any `enrich` call; it grants no
/// unrelated capability (audio, points, storage, HTTP).
pub const EVENTS_ENRICH: &str = "events.enrich";
/// Lets a plugin consume an already enriched event and return a typed
/// enforcement decision. Decisions remain proposals: the host owns validation,
/// conflict resolution, audit, and enforcement.
pub const EVENTS_DECIDE: &str = "events.decide";
/// Capability to read and write the host's shared, in-memory application
/// state values.
pub const APP_STATE: &str = "app.state";
/// Lets a first-party, trusted plugin own the remote-control gateway
/// lifecycle. Declaring it is not a grant: the host still enforces the
/// remote policy allowlist and session/grant checks on every call.
pub const REMOTE_CONTROL: &str = "remote.control";
/// Lets a plugin ask the host to execute one of the narrow, allowlisted
/// `host.call` operations (e.g. `remote.execute`) through the host's own
/// authorization. The plugin never receives a bearer token or a ControlApi.
pub const HOST_CALL: &str = "host.call";

/// Returns true when a manifest explicitly declares a capability or a
/// documented wildcard covering it. This gates host-owned protocol operations;
/// it does not restrict the normal OS permissions of a process executable.
/// Native plugins remain trusted code, while a future WASM adapter can enforce
/// the same declarations at its explicit host/WASI import boundary.
pub fn declares_capability(manifest: &PluginManifest, requested: &str) -> bool {
    manifest
        .capabilities
        .iter()
        .any(|declared| capability_matches(declared, requested))
}

/// Returns true when a manifest's `permissions` list explicitly declares
/// `requested` or a wildcard covering it. Like [`declares_capability`], a
/// declaration is necessary but not sufficient: the host still applies its
/// own policy.
pub fn declares_permission(manifest: &PluginManifest, requested: &str) -> bool {
    manifest
        .permissions
        .iter()
        .any(|declared| capability_matches(declared, requested))
}

/// Matches one declared name against one requested name. `*` matches
/// everything, a `namespace.*` entry matches names starting with
/// `namespace.`, and anything else must be equal.
pub fn capability_matches(declared: &str, requested: &str) -> bool {
    declared == "*"
        || declared == requested
        || (declared.ends_with(".*") && requested.starts_with(declared.trim_end_matches('*')))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enrich_capability_matches_exact_and_wildcard_declarations() {
        assert_eq!(EVENTS_ENRICH, "events.enrich");
        assert!(capability_matches("events.enrich", EVENTS_ENRICH));
        assert!(capability_matches("events.*", EVENTS_DECIDE));
        assert!(capability_matches("events.*", EVENTS_ENRICH));
        assert!(capability_matches("*", EVENTS_ENRICH));
        assert!(!capability_matches("events.publish", EVENTS_ENRICH));
        assert!(!capability_matches("audio.play", EVENTS_ENRICH));
    }
}
