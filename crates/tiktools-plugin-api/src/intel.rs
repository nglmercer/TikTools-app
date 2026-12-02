//! Provider-neutral stable enrichment DTOs shared by processors and the host.
//!
//! These types ARE the `event.intel` contract: processors build them, the
//! host validates them before promoting anything into the stable namespace,
//! and the automation contracts generate UI schema from them. Anything that
//! does not fit these shapes stays under `intel.providers.<pluginId>` as
//! provider-native JSON. Fields marked HOST-PROJECTED are filled by the host
//! (from text views), never by processors.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;

/// Stable provider-neutral enrichment attached by event processors.
/// Always optional on the event: the base trigger contract works with no
/// processor installed.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct EventIntel {
    /// Evidence about the chat comment text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment: Option<IntelComment>,
    /// Evidence about the commenting user's nickname and handle.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<IntelUser>,
    /// Set by the host, not by processors, when enrichment was incomplete.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub processing: Option<IntelProcessing>,
    /// Host-written operative decisions after evidence evaluation. The host
    /// reduces overlapping proposals by target and authority, so these values
    /// are control metadata, never processor-writable evidence.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub decisions: Vec<crate::EventDecision>,
    /// Provider-native JSON that does not fit the stable shapes, keyed by
    /// plugin id (`providers.<pluginId>`). Not validated against this contract.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub providers: Option<Value>,
}

/// Stable, provider-neutral evidence about one comment's text. Every field
/// is optional, absent fields are omitted on the wire, and unknown keys are
/// dropped when the host promotes the value. Text fields are limited to
/// [`MAX_INTEL_TEXT_CHARS`] characters; scores to `0.0..=1.0` unless noted.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct IntelComment {
    /// Processor-cleaned text (for example whitespace and Unicode tidied).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub normalized: Option<String>,
    /// The comment in Unicode normalization form C.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nfc: Option<String>,
    /// The comment in Unicode normalization form KC (compatibility folding).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nfkc: Option<String>,
    /// Case-folded text for case-insensitive comparison.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub casefolded: Option<String>,
    /// True when the processor shortened the text views to fit its limits.
    /// Omitted from the wire when false.
    #[serde(default, skip_serializing_if = "is_false")]
    pub truncated: bool,
    /// Detected language of the comment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<IntelLanguage>,
    /// Character-class counts and emoji, caps and repetition signals.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub composition: Option<IntelComposition>,
    /// Unicode oddities such as mixed scripts, invisible or bidirectional
    /// control characters and confusables.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unicode: Option<IntelUnicode>,
    /// Signs that the text was disguised to evade filters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub obfuscation: Option<IntelObfuscation>,
    /// Spam assessment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spam: Option<IntelSpam>,
    /// A detected emoji or symbol puzzle read back as words.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rebus: Option<IntelRebus>,
    /// HOST-PROJECTED from the selected text view.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tts: Option<IntelTts>,
}

/// Detected language of a text. `top` is the best guess as a language code
/// of at most 32 characters; scores are in `0.0..=1.0`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct IntelLanguage {
    /// Most likely language code of the text.
    pub top: String,
    /// Confidence in `top`, `0.0..=1.0`.
    pub confidence: f64,
    /// Alternative guesses, at most [`MAX_INTEL_LANGUAGE_CANDIDATES`].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub candidates: Option<Vec<IntelLanguageCandidate>>,
}

/// One alternative language guess.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct IntelLanguageCandidate {
    /// Language code, at most 32 characters.
    pub language: String,
    /// Confidence in this guess, `0.0..=1.0`.
    pub confidence: f64,
}

/// Observable makeup of a text, mirroring [`crate::TextComposition`]. Counts
/// are non-negative integers; ratios and scores are finite and not negative.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct IntelComposition {
    /// Every non-space character is emoji.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emoji_only: Option<bool>,
    /// Number of emoji (grapheme clusters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emoji_count: Option<u64>,
    /// Emoji count divided by non-whitespace clusters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emoji_ratio: Option<f64>,
    /// Number of alphabetic characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub letters: Option<u64>,
    /// Number of numeric characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub digits: Option<u64>,
    /// Has letters and none are lowercase.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub all_caps: Option<bool>,
    /// Contains stretched runs such as `hooooola`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub elongated: Option<bool>,
    /// Strength of the most repeated unit, `(repeats - 1) / repeats`; `0.0`
    /// when nothing repeats.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repetition_score: Option<f64>,
    /// Number of `http://` or `https://` links.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub urls: Option<u64>,
    /// Number of `@handle` mentions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mentions: Option<u64>,
}

/// Unicode-level suspicion signals for a text.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct IntelUnicode {
    /// Mixes writing systems within the text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mixed_scripts: Option<bool>,
    /// The processor judged the Unicode use suspicious overall.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suspicious: Option<bool>,
    /// Suspicion level, `0.0..=1.0`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub score: Option<f64>,
    /// Number of invisible or zero-width characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invisible: Option<u64>,
    /// Number of bidirectional control characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bidirectional: Option<u64>,
    /// Number of characters that look like other, more common ones.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confusables: Option<u64>,
}

/// Whether and how a text appears disguised to slip past word filters.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct IntelObfuscation {
    /// Obfuscation was judged present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detected: Option<bool>,
    /// Obfuscation level, `0.0..=1.0`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub score: Option<f64>,
    /// Letters swapped for digits or symbols (`h3ll0`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub leetspeak: Option<bool>,
    /// Padding with repeated characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repetition: Option<bool>,
    /// Long runs of punctuation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub punctuation_flood: Option<bool>,
    /// Mixed writing systems used to disguise words.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mixed_scripts: Option<bool>,
    /// Look-alike characters substituted for letters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confusables: Option<bool>,
    /// Provider-defined short reason codes: at most [`MAX_INTEL_FLAGS`]
    /// entries of [`MAX_INTEL_CODE_CHARS`] characters each.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flags: Option<Vec<String>>,
}

/// A processor's spam assessment of a comment.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct IntelSpam {
    /// Spam likelihood, `0.0..=1.0`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub score: Option<f64>,
    /// Human-readable reasons: at most [`MAX_INTEL_REASONS`] entries of 256
    /// characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reasons: Option<Vec<String>>,
    /// Name of the classifier that produced the score, at most 64 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// Whether `score` is calibrated rather than a raw model output.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calibrated: Option<bool>,
}

/// A possible rebus: emoji or symbols that stand in for words. The
/// candidate is the reading the processor proposes.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct IntelRebus {
    /// Proposed text reading, at most [`MAX_INTEL_TEXT_CHARS`] characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub candidate: Option<String>,
    /// Confidence in the reading, `0.0..=1.0`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confidence: Option<f64>,
    /// Strength of the rebus evidence, `0.0..=1.0`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub score: Option<f64>,
    /// The evidence is strong enough to act on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strong: Option<bool>,
}

/// Speakable rendering of a comment or nickname. HOST-PROJECTED: the host
/// fills it from the text view a processor selected (see
/// [`crate::resolve_text`]); processors do not write it. When `speak` is
/// false consumers must stay silent rather than fall back to raw text.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct IntelTts {
    /// Text to speak, at most [`MAX_INTEL_TEXT_CHARS`] characters.
    pub text: String,
    /// Language code of `text`, at most 32 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// Confidence in `language`, `0.0..=1.0`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confidence: Option<f64>,
    /// Where the text came from (view source, `intel` or `raw`), at most 64
    /// characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// False is an explicit instruction not to speak this text. Defaults to
    /// true and is omitted from the wire when true.
    #[serde(default = "default_speak", skip_serializing_if = "is_true")]
    pub speak: bool,
    /// Why the text should not be spoken, at most 128 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Phonetic hint for synthesis.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pronunciation: Option<IntelPronunciation>,
}

impl Default for IntelTts {
    fn default() -> Self {
        Self {
            text: String::new(),
            language: None,
            confidence: None,
            source: None,
            speak: true,
            reason: None,
            pronunciation: None,
        }
    }
}

/// Phonetic rendering of a text to help a speech engine.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct IntelPronunciation {
    /// Transcription in the International Phonetic Alphabet, at most 256
    /// characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ipa: Option<String>,
    /// Language code the transcription is for, at most 32 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// Regional variant, at most 32 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dialect: Option<String>,
    /// Confidence in the transcription, `0.0..=1.0`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confidence: Option<f64>,
}

/// Evidence about the user who produced an event.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct IntelUser {
    /// Display name evidence.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nickname: Option<IntelNickname>,
    /// Stable `@handle` evidence; never rewritten or spoken.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unique_id: Option<IntelHandle>,
}

/// Evidence about a user's display name, which may be rendered and spoken.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct IntelNickname {
    /// Cleaned display name, at most [`MAX_INTEL_TEXT_CHARS`] characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub normalized: Option<String>,
    /// Detected language of the display name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<IntelLanguage>,
    /// HOST-PROJECTED from the selected text view.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tts: Option<IntelTts>,
}

/// Language/composition evidence about a stable handle. Never a spoken
/// rendering: identity is never rewritten or pronounced from here.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct IntelHandle {
    /// Detected language of the handle text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<IntelLanguage>,
    /// Character makeup of the handle.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub composition: Option<IntelComposition>,
}

/// Health of the enrichment pass for one event.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct IntelProcessing {
    /// `"degraded"` when at least one processor failed or returned an invalid
    /// result; absent entirely when everything succeeded.
    pub status: String,
}

fn is_false(value: &bool) -> bool {
    !value
}

fn is_true(value: &bool) -> bool {
    *value
}

fn default_speak() -> bool {
    true
}

/// Bounds every plugin-controlled string and collection promoted into the
/// stable namespace, on top of the result-level byte cap.
pub const MAX_INTEL_TEXT_CHARS: usize = 8_192;
/// Longest short code string (flags) in characters.
pub const MAX_INTEL_CODE_CHARS: usize = 64;
/// Most alternative languages kept on one [`IntelLanguage`].
pub const MAX_INTEL_LANGUAGE_CANDIDATES: usize = 8;
/// Most obfuscation flags kept on one [`IntelObfuscation`].
pub const MAX_INTEL_FLAGS: usize = 16;
/// Most reasons kept on one [`IntelSpam`].
pub const MAX_INTEL_REASONS: usize = 8;

/// Why a processor-supplied `intel` annotation was rejected.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum IntelError {
    /// The value does not deserialize into the contract shape.
    #[error("intel field `{field}` is not the expected shape: {message}")]
    Shape {
        /// Path of the offending annotation, such as `comment` or `user`.
        field: String,
        /// The deserialization error text.
        message: String,
    },
    /// A string exceeds `max` characters.
    #[error("intel field `{field}` exceeds {max} characters")]
    TooLong {
        /// Dotted path of the offending field, such as `comment.tts.text`.
        field: String,
        /// The character limit that was exceeded.
        max: usize,
    },
    /// A list has more than `max` entries.
    #[error("intel field `{field}` allows at most {max} entries")]
    TooMany {
        /// Dotted path of the offending list, such as `comment.spam.reasons`.
        field: String,
        /// The entry limit that was exceeded.
        max: usize,
    },
    /// A score is not finite or outside `0.0..=1.0` (or a ratio is negative).
    #[error("intel field `{field}` must be within 0.0..=1.0")]
    OutOfRange {
        /// Dotted path of the offending score or ratio.
        field: String,
    },
}

fn check_text(value: Option<&str>, field: &str, max: usize) -> Result<(), IntelError> {
    if value.is_some_and(|text| text.chars().count() > max) {
        return Err(IntelError::TooLong {
            field: field.to_owned(),
            max,
        });
    }
    Ok(())
}

fn check_unit(value: Option<f64>, field: &str) -> Result<(), IntelError> {
    if value.is_some_and(|confidence| !confidence.is_finite() || !(0.0..=1.0).contains(&confidence))
    {
        return Err(IntelError::OutOfRange {
            field: field.to_owned(),
        });
    }
    Ok(())
}

fn check_ratio(value: Option<f64>, field: &str) -> Result<(), IntelError> {
    if value.is_some_and(|ratio| !ratio.is_finite() || ratio < 0.0) {
        return Err(IntelError::OutOfRange {
            field: field.to_owned(),
        });
    }
    Ok(())
}

impl IntelLanguage {
    /// Checks code lengths, candidate count and confidence ranges; `field` prefixes the path in errors.
    pub fn validate(&self, field: &str) -> Result<(), IntelError> {
        check_text(Some(&self.top), &format!("{field}.top"), 32)?;
        check_unit(Some(self.confidence), &format!("{field}.confidence"))?;
        if let Some(candidates) = &self.candidates {
            if candidates.len() > MAX_INTEL_LANGUAGE_CANDIDATES {
                return Err(IntelError::TooMany {
                    field: format!("{field}.candidates"),
                    max: MAX_INTEL_LANGUAGE_CANDIDATES,
                });
            }
            for candidate in candidates {
                check_text(
                    Some(&candidate.language),
                    &format!("{field}.candidates.language"),
                    32,
                )?;
                check_unit(
                    Some(candidate.confidence),
                    &format!("{field}.candidates.confidence"),
                )?;
            }
        }
        Ok(())
    }
}

impl IntelComposition {
    /// Checks that the ratio and repetition score are finite and not negative.
    pub fn validate(&self, field: &str) -> Result<(), IntelError> {
        check_ratio(self.emoji_ratio, &format!("{field}.emojiRatio"))?;
        check_ratio(self.repetition_score, &format!("{field}.repetitionScore"))?;
        Ok(())
    }
}

impl IntelUnicode {
    /// Checks that the suspicion score is within `0.0..=1.0`.
    pub fn validate(&self, field: &str) -> Result<(), IntelError> {
        check_unit(self.score, &format!("{field}.score"))?;
        Ok(())
    }
}

impl IntelObfuscation {
    /// Checks the score range, flag count and flag lengths.
    pub fn validate(&self, field: &str) -> Result<(), IntelError> {
        check_unit(self.score, &format!("{field}.score"))?;
        if let Some(flags) = &self.flags {
            if flags.len() > MAX_INTEL_FLAGS {
                return Err(IntelError::TooMany {
                    field: format!("{field}.flags"),
                    max: MAX_INTEL_FLAGS,
                });
            }
            for flag in flags {
                check_text(Some(flag), &format!("{field}.flags"), MAX_INTEL_CODE_CHARS)?;
            }
        }
        Ok(())
    }
}

impl IntelSpam {
    /// Checks the score range, reason count and lengths, and the model name length.
    pub fn validate(&self, field: &str) -> Result<(), IntelError> {
        check_unit(self.score, &format!("{field}.score"))?;
        if let Some(reasons) = &self.reasons {
            if reasons.len() > MAX_INTEL_REASONS {
                return Err(IntelError::TooMany {
                    field: format!("{field}.reasons"),
                    max: MAX_INTEL_REASONS,
                });
            }
            for reason in reasons {
                check_text(Some(reason), &format!("{field}.reasons"), 256)?;
            }
        }
        check_text(self.model.as_deref(), &format!("{field}.model"), 64)?;
        Ok(())
    }
}

impl IntelRebus {
    /// Checks the candidate length and the confidence and score ranges.
    pub fn validate(&self, field: &str) -> Result<(), IntelError> {
        check_text(
            self.candidate.as_deref(),
            &format!("{field}.candidate"),
            MAX_INTEL_TEXT_CHARS,
        )?;
        check_unit(self.confidence, &format!("{field}.confidence"))?;
        check_unit(self.score, &format!("{field}.score"))?;
        Ok(())
    }
}

impl IntelPronunciation {
    /// Checks the transcription, language and dialect lengths and the confidence range.
    pub fn validate(&self, field: &str) -> Result<(), IntelError> {
        check_text(self.ipa.as_deref(), &format!("{field}.ipa"), 256)?;
        check_text(self.language.as_deref(), &format!("{field}.language"), 32)?;
        check_text(self.dialect.as_deref(), &format!("{field}.dialect"), 32)?;
        check_unit(self.confidence, &format!("{field}.confidence"))?;
        Ok(())
    }
}

impl IntelTts {
    /// Checks the text, language, source and reason lengths and the confidence range, then the pronunciation.
    pub fn validate(&self, field: &str) -> Result<(), IntelError> {
        check_text(Some(&self.text), field, MAX_INTEL_TEXT_CHARS)?;
        check_text(self.language.as_deref(), &format!("{field}.language"), 32)?;
        check_unit(self.confidence, &format!("{field}.confidence"))?;
        check_text(self.source.as_deref(), &format!("{field}.source"), 64)?;
        check_text(self.reason.as_deref(), &format!("{field}.reason"), 128)?;
        if let Some(pronunciation) = &self.pronunciation {
            pronunciation.validate(&format!("{field}.pronunciation"))?;
        }
        Ok(())
    }
}

impl IntelComment {
    /// Validates every present section of the comment, with errors prefixed `comment.`.
    pub fn validate(&self) -> Result<(), IntelError> {
        check_text(
            self.normalized.as_deref(),
            "comment.normalized",
            MAX_INTEL_TEXT_CHARS,
        )?;
        check_text(self.nfc.as_deref(), "comment.nfc", MAX_INTEL_TEXT_CHARS)?;
        check_text(self.nfkc.as_deref(), "comment.nfkc", MAX_INTEL_TEXT_CHARS)?;
        check_text(
            self.casefolded.as_deref(),
            "comment.casefolded",
            MAX_INTEL_TEXT_CHARS,
        )?;
        if let Some(language) = &self.language {
            language.validate("comment.language")?;
        }
        if let Some(composition) = &self.composition {
            composition.validate("comment.composition")?;
        }
        if let Some(unicode) = &self.unicode {
            unicode.validate("comment.unicode")?;
        }
        if let Some(obfuscation) = &self.obfuscation {
            obfuscation.validate("comment.obfuscation")?;
        }
        if let Some(spam) = &self.spam {
            spam.validate("comment.spam")?;
        }
        if let Some(rebus) = &self.rebus {
            rebus.validate("comment.rebus")?;
        }
        if let Some(tts) = &self.tts {
            tts.validate("comment.tts")?;
        }
        Ok(())
    }
}

impl IntelNickname {
    /// Checks the normalized name length and validates the nested language and TTS view.
    pub fn validate(&self, field: &str) -> Result<(), IntelError> {
        check_text(
            self.normalized.as_deref(),
            &format!("{field}.normalized"),
            MAX_INTEL_TEXT_CHARS,
        )?;
        if let Some(language) = &self.language {
            language.validate(&format!("{field}.language"))?;
        }
        if let Some(tts) = &self.tts {
            tts.validate(&format!("{field}.tts"))?;
        }
        Ok(())
    }
}

impl IntelHandle {
    /// Validates the nested language and composition.
    pub fn validate(&self, field: &str) -> Result<(), IntelError> {
        if let Some(language) = &self.language {
            language.validate(&format!("{field}.language"))?;
        }
        if let Some(composition) = &self.composition {
            composition.validate(&format!("{field}.composition"))?;
        }
        Ok(())
    }
}

impl IntelUser {
    /// Validates the nickname and handle, with errors prefixed `user.`.
    pub fn validate(&self) -> Result<(), IntelError> {
        if let Some(nickname) = &self.nickname {
            nickname.validate("user.nickname")?;
        }
        if let Some(handle) = &self.unique_id {
            handle.validate("user.uniqueId")?;
        }
        Ok(())
    }
}

fn shape_error(field: &str, error: serde_json::Error) -> IntelError {
    IntelError::Shape {
        field: field.to_owned(),
        message: error.to_string(),
    }
}

/// Validates one processor `comment` annotation and returns its canonical
/// form. Unknown keys are dropped: only contract fields promote into the
/// stable namespace.
pub fn canonical_stable_comment(value: &Value) -> Result<Value, IntelError> {
    let comment: IntelComment =
        serde_json::from_value(value.clone()).map_err(|error| shape_error("comment", error))?;
    comment.validate()?;
    serde_json::to_value(&comment).map_err(|error| shape_error("comment", error))
}

/// Validates one processor `user` annotation and returns its canonical form.
pub fn canonical_stable_user(value: &Value) -> Result<Value, IntelError> {
    let user: IntelUser =
        serde_json::from_value(value.clone()).map_err(|error| shape_error("user", error))?;
    user.validate()?;
    serde_json::to_value(&user).map_err(|error| shape_error("user", error))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn canonical_form_drops_unknown_keys_and_enforces_bounds() {
        let canonical = canonical_stable_comment(&json!({
            "normalized": "hello",
            "language": {"top": "en", "confidence": 0.9},
            "composition": {"emojiOnly": true, "whitespace": 2},
            "futureField": {"nested": true},
        }))
        .unwrap();
        assert_eq!(canonical["normalized"], "hello");
        assert!(canonical.get("futureField").is_none());
        assert!(canonical["composition"].get("whitespace").is_none());

        assert!(canonical_stable_comment(&json!({
            "language": {"top": "en", "confidence": 1.5},
        }))
        .is_err());
        assert!(canonical_stable_comment(&json!({
            "spam": {"reasons": ["a", "b", "c", "d", "e", "f", "g", "h", "i"]},
        }))
        .is_err());
        assert!(canonical_stable_comment(&json!("not-an-object")).is_err());
    }

    #[test]
    fn user_validation_covers_nickname_and_handle() {
        let canonical = canonical_stable_user(&json!({
            "nickname": {"normalized": "Viewer", "extra": 1},
            "uniqueId": {"composition": {"emojiOnly": false}},
        }))
        .unwrap();
        assert!(canonical["nickname"].get("extra").is_none());
        assert!(canonical_stable_user(&json!({
            "nickname": {"tts": {"text": "x", "confidence": 9.0}},
        }))
        .is_err());
    }
}
