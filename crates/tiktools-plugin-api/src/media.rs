//! JSON-safe media references and host media capability messages.
//!
//! A media reference is metadata plus a canonical path. It is deliberately a
//! reference to an existing user file: the host never copies the file into a
//! plugin directory or into the application data directory. Untrusted
//! runtimes must pass the reference back to the host capability broker instead
//! of opening the path themselves.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Version stamped into every file or directory reference
/// (`referenceVersion`). References that omit it are read as this version.
pub const MEDIA_REFERENCE_VERSION: u32 = 1;

/// Broad media category, serialized in kebab-case. Used to filter pickers
/// and to describe a referenced file.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum MediaKind {
    /// Sound files such as WAV or MP3. The default.
    #[default]
    Audio,
    /// Video files.
    Video,
    /// Still images.
    Image,
    /// Anything else.
    Other,
}

/// Reference to an existing user file, as JSON. It carries the canonical
/// path plus metadata, never the file bytes. Untrusted runtimes hand it back
/// to the host capability broker instead of opening the path themselves.
/// Only `path` is required on the wire; the host fills in the rest.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct MediaFileRef {
    /// Contract version, [`MEDIA_REFERENCE_VERSION`] when omitted.
    #[serde(default = "default_media_reference_version")]
    pub reference_version: u32,
    /// Canonical absolute path of the file, UTF-8.
    pub path: String,
    /// Parent directory of `path`. Empty until the host fills it in.
    #[serde(default)]
    pub directory: String,
    /// File name with extension. Empty until the host fills it in.
    #[serde(default)]
    pub name: String,
    /// File extension without the dot. Empty until the host fills it in.
    #[serde(default)]
    pub extension: String,
    /// Media category the host classified the file as, if known.
    #[serde(default)]
    pub kind: Option<MediaKind>,
    /// File size in bytes; `0` until the host fills it in.
    #[serde(default)]
    pub size_bytes: u64,
    /// Last modification time as milliseconds since the Unix epoch, if known.
    #[serde(default)]
    pub modified_at: Option<u64>,
    /// MIME type derived from the kind and extension, if known.
    #[serde(default)]
    pub mime_type: Option<String>,
}

impl MediaFileRef {
    /// Creates a minimal reference for a host capability request. The host
    /// fills metadata and validates the path before it is opened or played.
    pub fn from_path(path: impl Into<String>) -> Self {
        Self {
            reference_version: MEDIA_REFERENCE_VERSION,
            path: path.into(),
            directory: String::new(),
            name: String::new(),
            extension: String::new(),
            kind: None,
            size_bytes: 0,
            modified_at: None,
            mime_type: None,
        }
    }
}

/// Reference to an existing user directory, with the same rules as
/// [`MediaFileRef`]: a canonical path the host re-validates before use.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct MediaDirectoryRef {
    /// Contract version, [`MEDIA_REFERENCE_VERSION`] when omitted.
    #[serde(default = "default_media_reference_version")]
    pub reference_version: u32,
    /// Canonical absolute path of the directory, UTF-8.
    pub path: String,
    /// Directory name; empty until the host fills it in.
    #[serde(default)]
    pub name: String,
}

impl MediaDirectoryRef {
    /// Creates a minimal reference for a host capability request; the host
    /// fills the metadata and validates the path.
    pub fn from_path(path: impl Into<String>) -> Self {
        Self {
            reference_version: MEDIA_REFERENCE_VERSION,
            path: path.into(),
            name: String::new(),
        }
    }
}

/// Whether a picker selects a file or a directory, serialized in lowercase.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum MediaPickerMode {
    /// Select one file. The default.
    #[default]
    File,
    /// Select one directory.
    Directory,
}

/// Options for a `media.pick` request. Every field is optional on the wire;
/// the defaults pick one audio file with no extension filter.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MediaPickerOptions {
    /// File or directory selection.
    #[serde(default)]
    pub mode: MediaPickerMode,
    /// Media category the picker should offer.
    #[serde(default)]
    pub kind: MediaKind,
    /// Title of the picker dialog.
    #[serde(default)]
    pub title: Option<String>,
    /// Directory the picker opens in.
    #[serde(default)]
    pub initial_directory: Option<String>,
    /// Allowed file extensions; empty means the kind's usual set.
    #[serde(default)]
    pub extensions: Vec<String>,
}

impl Default for MediaPickerOptions {
    fn default() -> Self {
        Self {
            mode: MediaPickerMode::File,
            kind: MediaKind::Audio,
            title: None,
            initial_directory: None,
            extensions: Vec::new(),
        }
    }
}

/// What a picker returned. Serialized with a kebab-case `type` tag
/// (`"file"` or `"directory"`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, JsonSchema)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum MediaSelection {
    /// A file was chosen.
    File {
        /// The chosen file.
        file: MediaFileRef,
    },
    /// A directory was chosen.
    Directory {
        /// The chosen directory.
        directory: MediaDirectoryRef,
    },
}

/// What to do when a sound is requested while the same one is still
/// playing, serialized in kebab-case.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "kebab-case")]
pub enum AudioOverlap {
    /// Play over the running sound. The default.
    #[default]
    Allow,
    /// Stop the running sound and start again.
    Restart,
    /// Ignore the new request.
    Drop,
}

/// Options for an `audio.play` request.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AudioPlayOptions {
    /// Playback gain from `0.0` (silent) to `1.0` (full); defaults to `1.0`.
    #[serde(default = "default_volume")]
    pub volume: f32,
    /// Policy for overlapping playback of the same sound.
    #[serde(default)]
    pub overlap: AudioOverlap,
}

impl Default for AudioPlayOptions {
    fn default() -> Self {
        Self {
            volume: 1.0,
            overlap: AudioOverlap::Allow,
        }
    }
}

/// Outcome of an `audio.play` request.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct AudioPlaybackResult {
    /// True when playback started.
    pub played: bool,
    /// Why nothing played, when `played` is false.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Number of sounds playing after the request.
    pub active_players: usize,
}

/// Key under which an action result asks the host to play audio (a host
/// intent carrying a [`MediaFileRef`] and [`AudioPlayOptions`]).
pub const AUDIO_PLAY_INTENT: &str = "playAudio";
/// Capability name for the media picker; same value as
/// [`crate::capabilities::MEDIA_PICK`].
pub const CAPABILITY_MEDIA_PICK: &str = "media.pick";
/// Capability name for reading a referenced media file; same value as
/// [`crate::capabilities::MEDIA_READ`].
pub const CAPABILITY_MEDIA_READ: &str = "media.read";
/// Capability name for audio playback; same value as
/// [`crate::capabilities::AUDIO_PLAY`].
pub const CAPABILITY_AUDIO_PLAY: &str = "audio.play";

fn default_media_reference_version() -> u32 {
    MEDIA_REFERENCE_VERSION
}

fn default_volume() -> f32 {
    1.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn media_selection_is_json_safe_and_does_not_embed_file_bytes() {
        let selection = MediaSelection::File {
            file: MediaFileRef {
                reference_version: MEDIA_REFERENCE_VERSION,
                path: "/music/alert.wav".to_owned(),
                directory: "/music".to_owned(),
                name: "alert.wav".to_owned(),
                extension: "wav".to_owned(),
                kind: Some(MediaKind::Audio),
                size_bytes: 12,
                modified_at: Some(42),
                mime_type: Some("audio/wav".to_owned()),
            },
        };
        let json = serde_json::to_value(&selection).unwrap();
        assert_eq!(json["type"], "file");
        assert_eq!(json["file"]["path"], "/music/alert.wav");
        assert!(json.get("bytes").is_none());
    }

    #[test]
    fn minimal_file_reference_can_be_created_by_a_process_plugin() {
        let reference: MediaFileRef =
            serde_json::from_value(serde_json::json!({"path":"/music/alert.wav"})).unwrap();
        assert_eq!(reference.reference_version, MEDIA_REFERENCE_VERSION);
        assert_eq!(reference.path, "/music/alert.wav");
    }
}
