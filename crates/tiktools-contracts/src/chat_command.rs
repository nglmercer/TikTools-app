//! Bot-style chat command parsing for the automation envelope.
//!
//! A comment is command-shaped when it starts with one of the recognized
//! prefix characters immediately followed by a token that begins with an
//! alphanumeric character: `!play vaundy` parses, `! play` and `!!play` do
//! not. The parse is a pure function of the comment, so the host derives the
//! envelope fields authoritatively instead of trusting whatever a replayed
//! or pasted event carries.

use serde_json::{Map, Value};

/// Prefix characters recognized as command introductions. `!` is the Twitch
/// convention, `/` the Discord one, `-` and `.` appear in regional bots. The
/// command name is the real gate for filtering, so recognizing several
/// prefixes costs nothing: rules match on `event.data.command` and viewers
/// may type whichever prefix their muscle memory picks.
/// ? Moderation & utility bots
/// - / > / $ Music bots, custom CLI-style chat tools, AI skills ($ in ChatGPT)
pub const CHAT_COMMAND_PREFIXES: [char; 7] = ['!', '/', '-', '.', '$', '>', '?'];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatCommand {
    /// The single character that introduced the command.
    pub prefix: char,
    /// Command token without the prefix, lowercased so filters compare
    /// canonically regardless of how the viewer capitalized it.
    pub command: String,
    /// Everything after the command token, trimmed. Empty when the viewer
    /// typed the bare command.
    pub args: String,
}

/// Parses a command-shaped comment. Returns `None` for ordinary chat.
///
/// ```
/// use tiktools_contracts::parse_chat_command;
/// let parsed = parse_chat_command("!Play  vaundy tokyo flash  ").unwrap();
/// assert_eq!(parsed.command, "play");
/// assert_eq!(parsed.args, "vaundy tokyo flash");
/// assert!(parse_chat_command("! play").is_none());
/// ```
pub fn parse_chat_command(comment: &str) -> Option<ChatCommand> {
    let prefix = comment.chars().next()?;
    if !CHAT_COMMAND_PREFIXES.contains(&prefix) {
        return None;
    }
    let rest = &comment[prefix.len_utf8()..];
    let token_end = rest.find(char::is_whitespace).unwrap_or(rest.len());
    let token = &rest[..token_end];
    if !token.chars().next()?.is_alphanumeric() {
        return None;
    }
    Some(ChatCommand {
        prefix,
        command: token.to_lowercase(),
        args: rest[token_end..].trim().to_owned(),
    })
}

/// Derives the `command`/`args`/`prefix` keys of a chat automation `data`
/// object from its `comment`, inserting or replacing them. Keys are removed
/// when the comment is not command-shaped, so a replayed or pasted envelope
/// cannot carry forged parse results into filter matching.
pub fn apply_chat_command_fields(data: &mut Map<String, Value>) {
    let comment = data.get("comment").and_then(Value::as_str).unwrap_or("");
    match parse_chat_command(comment) {
        Some(parsed) => {
            data.insert("command".to_owned(), Value::String(parsed.command));
            data.insert("args".to_owned(), Value::String(parsed.args));
            data.insert(
                "prefix".to_owned(),
                Value::String(parsed.prefix.to_string()),
            );
        }
        None => {
            data.remove("command");
            data.remove("args");
            data.remove("prefix");
        }
    }
}

/// Canonicalizes the command fields of one automation event value when it is
/// a chat envelope with an object payload. Both `tiktok.chat` and the generic
/// `live.chat` qualify: a rule stored with either trigger evaluates the same
/// parsed fields. Other event types pass through untouched.
pub fn canonicalize_chat_event(event: &mut Value) {
    let chat = matches!(
        event.get("type").and_then(Value::as_str),
        Some("tiktok.chat") | Some("live.chat")
    );
    if !chat {
        return;
    }
    if let Some(data) = event.get_mut("data").and_then(Value::as_object_mut) {
        apply_chat_command_fields(data);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_bang_command_with_args() {
        let parsed = parse_chat_command("!play vaundy").expect("command");
        assert_eq!(parsed.prefix, '!');
        assert_eq!(parsed.command, "play");
        assert_eq!(parsed.args, "vaundy");
    }

    #[test]
    fn parses_every_recognized_prefix() {
        for prefix in CHAT_COMMAND_PREFIXES {
            let parsed = parse_chat_command(&format!("{prefix}skip")).expect("command");
            assert_eq!(parsed.command, "skip");
            assert_eq!(parsed.args, "");
        }
    }

    #[test]
    fn lowercases_the_command_but_not_the_args() {
        let parsed = parse_chat_command("!PLAY Vaundy TOKYO").expect("command");
        assert_eq!(parsed.command, "play");
        assert_eq!(parsed.args, "Vaundy TOKYO");
    }

    #[test]
    fn trims_whitespace_around_args() {
        let parsed = parse_chat_command("!play   vaundy tokyo flash  ").expect("command");
        assert_eq!(parsed.args, "vaundy tokyo flash");
    }

    #[test]
    fn bare_command_has_empty_args() {
        let parsed = parse_chat_command("!skip").expect("command");
        assert_eq!(parsed.args, "");
    }

    #[test]
    fn rejects_space_between_prefix_and_token() {
        assert_eq!(parse_chat_command("! play"), None);
    }

    #[test]
    fn rejects_repeated_prefix() {
        assert_eq!(parse_chat_command("!!play"), None);
    }

    #[test]
    fn rejects_prefix_only() {
        assert_eq!(parse_chat_command("!"), None);
    }

    #[test]
    fn rejects_ordinary_chat() {
        assert_eq!(parse_chat_command("hola chat"), None);
        assert_eq!(parse_chat_command(""), None);
    }

    #[test]
    fn rejects_spanish_dialogue_dash_with_space() {
        assert_eq!(parse_chat_command("- hola, ¿qué tal?"), None);
    }

    #[test]
    fn accepts_unicode_command_tokens() {
        let parsed = parse_chat_command("!canción").expect("command");
        assert_eq!(parsed.command, "canción");
    }

    #[test]
    fn inverted_spanish_marks_are_not_prefixes() {
        assert_eq!(parse_chat_command("¡play!"), None);
    }

    #[test]
    fn canonicalize_inserts_parse_fields() {
        let mut event = json!({
            "type": "tiktok.chat",
            "data": {"comment": "!play vaundy", "msgId": "1"}
        });
        canonicalize_chat_event(&mut event);
        assert_eq!(event["data"]["command"], "play");
        assert_eq!(event["data"]["args"], "vaundy");
        assert_eq!(event["data"]["prefix"], "!");
    }

    #[test]
    fn canonicalize_strips_forged_fields_from_plain_chat() {
        let mut event = json!({
            "type": "tiktok.chat",
            "data": {"comment": "hola", "command": "play", "args": "x", "prefix": "!"}
        });
        canonicalize_chat_event(&mut event);
        assert!(event["data"].get("command").is_none());
        assert!(event["data"].get("args").is_none());
        assert!(event["data"].get("prefix").is_none());
    }

    #[test]
    fn canonicalize_overwrites_stale_parse_results() {
        let mut event = json!({
            "type": "tiktok.chat",
            "data": {"comment": "!skip", "command": "play", "args": "forged"}
        });
        canonicalize_chat_event(&mut event);
        assert_eq!(event["data"]["command"], "skip");
        assert_eq!(event["data"]["args"], "");
    }

    #[test]
    fn canonicalize_ignores_other_event_types() {
        let mut event = json!({
            "type": "tiktok.gift",
            "data": {"comment": "!play", "giftName": "Rose"}
        });
        canonicalize_chat_event(&mut event);
        assert!(event["data"].get("command").is_none());
    }

    #[test]
    fn canonicalize_applies_to_the_generic_live_chat_type() {
        // Rules stored with the generic trigger evaluate the same parsed
        // fields, and the test harness rewrites a pasted envelope's type to
        // the trigger under test — which is `live.chat` there.
        let mut event = json!({
            "type": "live.chat",
            "data": {"comment": "!play vaundy"}
        });
        canonicalize_chat_event(&mut event);
        assert_eq!(event["data"]["command"], "play");
        assert_eq!(event["data"]["args"], "vaundy");
    }
}
