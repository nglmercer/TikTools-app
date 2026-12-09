//! `live` commands.

use serde_json::Value;
use tiktools_client::{ClientError, TikToolsClient};
use tiktools_control_api::modules::live::{LiveChannelsParams, LiveConnectParams, LivePickParams};
use tiktools_control_api::modules::ui::LiveHistoryParams;

use super::args::{flag_value, split_first};
use super::spec::{DomainSpec, VerbSpec};
use super::{CommandError, result_value};

pub enum Command {
    Connect {
        unique_id: String,
        session_cookie: String,
        room_id: Option<String>,
    },
    Pick {
        session_cookie: String,
    },
    Channels {
        keyword: Option<String>,
        offset: Option<u32>,
        limit: Option<u32>,
        session_cookie: String,
    },
    Disconnect,
    Status,
    History {
        kinds: Vec<String>,
        author: Option<String>,
        text: Option<String>,
        since_ms: Option<i64>,
        until_ms: Option<i64>,
        limit: Option<usize>,
        creator: Option<String>,
    },
}

pub(crate) const SPEC: DomainSpec = DomainSpec {
    domain: "live",
    summary: "TikTok LIVE connection",
    verbs: &[
        VerbSpec::new(
            "connect",
            "live connect --unique-id <id> [--session-cookie <cookie>|--guest] [--room-id <id>]",
            "connect to a live room",
        ),
        VerbSpec::new(
            "pick",
            "live pick [--session-cookie <cookie>|--guest]",
            "pick a live room interactively",
        ),
        VerbSpec::new(
            "channels",
            "live channels [--keyword text] [--offset N] [--limit N] [--session-cookie <cookie>]",
            "discover live channels; works without a session",
        ),
        VerbSpec::new(
            "disconnect",
            "live disconnect",
            "disconnect from the current room",
        )
        .destructive(),
        VerbSpec::new("status", "live status", "current connection status"),
        VerbSpec::new(
            "history",
            "live history [--type kind]... [--author text] [--text text] [--since spec] [--until spec] [--limit N] [--creator id]",
            "read the bounded live event history",
        ),
    ],
};

pub fn parse(args: &[String]) -> Result<Command, CommandError> {
    let (verb, rest) = split_first(args, "live <verb> ...")?;
    match verb {
        "connect" => {
            let unique_id = flag_value(rest, "--unique-id")
                .ok_or_else(|| "live connect needs --unique-id <id>".to_owned())?;
            let session_cookie = session_cookie(rest, "live connect")?;
            Ok(Command::Connect {
                unique_id,
                session_cookie,
                room_id: flag_value(rest, "--room-id"),
            })
        }
        "pick" => {
            let session_cookie = session_cookie(rest, "live pick")?;
            Ok(Command::Pick { session_cookie })
        }
        "channels" => Ok(Command::Channels {
            keyword: flag_value(rest, "--keyword"),
            offset: flag_u32(rest, "--offset")?,
            limit: flag_u32(rest, "--limit")?,
            // Discovery works without a session (guest bootstrap), so the
            // cookie is optional here, unlike connect/pick.
            session_cookie: optional_session_cookie(rest),
        }),
        "disconnect" => Ok(Command::Disconnect),
        "status" => Ok(Command::Status),
        "history" => Ok(Command::History {
            kinds: flag_values(rest, "--type")?,
            author: flag_value(rest, "--author"),
            text: flag_value(rest, "--text"),
            since_ms: flag_time_ms(rest, "--since")?,
            until_ms: flag_time_ms(rest, "--until")?,
            limit: flag_usize(rest, "--limit")?,
            creator: flag_value(rest, "--creator"),
        }),
        other => Err(format!("unknown live verb `{other}`").into()),
    }
}

/// Reads a numeric `--flag`; a present but non-numeric value is an error
/// rather than a silent default.
fn flag_u32(args: &[String], flag: &str) -> Result<Option<u32>, CommandError> {
    match flag_value(args, flag) {
        Some(raw) => Ok(Some(raw.parse::<u32>().map_err(|_| -> CommandError {
            format!("{flag} needs a whole number").into()
        })?)),
        None => Ok(None),
    }
}

/// Session cookie from `--session-cookie` or `TIKTOOLS_SESSION_COOKIE`;
/// the flag wins when both are set. The cookie value never appears in
/// usage text or diagnostics.
fn session_cookie(args: &[String], usage: &str) -> Result<String, CommandError> {
    if args.iter().any(|arg| arg == "--guest") {
        // The native connector treats blank/whitespace cookies as guest mode.
        return Ok(" ".to_owned());
    }
    let value = optional_session_cookie(args);
    if value.is_empty() {
        return Err(format!(
            "{usage} needs --session-cookie <cookie>, TIKTOOLS_SESSION_COOKIE, or --guest"
        )
        .into());
    }
    Ok(value)
}

fn optional_session_cookie(args: &[String]) -> String {
    flag_value(args, "--session-cookie")
        .or_else(|| {
            std::env::var("TIKTOOLS_SESSION_COOKIE")
                .ok()
                .filter(|value| !value.trim().is_empty())
        })
        .unwrap_or_default()
}

pub async fn execute(client: &TikToolsClient, command: Command) -> Result<Value, ClientError> {
    match command {
        Command::Connect {
            unique_id,
            session_cookie,
            room_id,
        } => result_value(
            client
                .live_connect(LiveConnectParams {
                    unique_id,
                    session_cookie,
                    room_id,
                })
                .await?,
        ),
        Command::Pick { session_cookie } => {
            result_value(client.live_pick(LivePickParams { session_cookie }).await?)
        }
        Command::Channels {
            keyword,
            offset,
            limit,
            session_cookie,
        } => result_value(
            client
                .live_channels(LiveChannelsParams {
                    keyword,
                    offset,
                    limit,
                    session_cookie,
                })
                .await?,
        ),
        Command::Disconnect => result_value(client.live_disconnect().await?),
        Command::Status => result_value(client.live_status().await?),
        Command::History {
            kinds,
            author,
            text,
            since_ms,
            until_ms,
            limit,
            creator,
        } => result_value(
            client
                .live_history(LiveHistoryParams {
                    creator,
                    kinds: if kinds.is_empty() { None } else { Some(kinds) },
                    author,
                    text,
                    since_ms,
                    until_ms,
                    limit,
                })
                .await?,
        ),
    }
}

/// Every value of a repeated `--flag`; a trailing flag with no value is an
/// error rather than a silently dropped kind.
fn flag_values(args: &[String], flag: &str) -> Result<Vec<String>, CommandError> {
    let mut values = Vec::new();
    for pair in args.windows(2) {
        if pair[0] == flag {
            values.push(pair[1].clone());
        }
    }
    if args.last().is_some_and(|last| last == flag) {
        return Err(format!("{flag} needs a value").into());
    }
    Ok(values)
}

fn flag_usize(args: &[String], flag: &str) -> Result<Option<usize>, CommandError> {
    match flag_value(args, flag) {
        Some(raw) => Ok(Some(raw.parse::<usize>().map_err(|_| -> CommandError {
            format!("{flag} needs a whole number").into()
        })?)),
        None => Ok(None),
    }
}

/// Reads a `--flag` time spec: a plain integer is unix milliseconds, while a
/// `30s`/`10m`/`2h`/`7d` suffix means that long ago from now.
fn flag_time_ms(args: &[String], flag: &str) -> Result<Option<i64>, CommandError> {
    match flag_value(args, flag) {
        Some(raw) => {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_err(|_| -> CommandError {
                    "system time before unix epoch".to_owned().into()
                })?;
            let now_ms = i64::try_from(now.as_millis())
                .map_err(|_| -> CommandError { "system time too large".to_owned().into() })?;
            Ok(Some(parse_time_spec(&raw, now_ms).map_err(
                |error| -> CommandError {
                    format!("{flag} needs a valid time spec: {error}").into()
                },
            )?))
        }
        None => Ok(None),
    }
}

/// Parses a time spec: unix milliseconds or a `30s`/`10m`/`2h`/`7d` duration ago.
fn parse_time_spec(raw: &str, now_ms: i64) -> Result<i64, String> {
    let raw = raw.trim();
    if raw.is_empty() || raw.starts_with('-') {
        return Err(format!("invalid time spec `{raw}`"));
    }
    let (digits, unit_ms) = if let Some(d) = raw.strip_suffix('s') {
        (d, 1_000_i64)
    } else if let Some(d) = raw.strip_suffix('m') {
        (d, 60_000_i64)
    } else if let Some(d) = raw.strip_suffix('h') {
        (d, 3_600_000_i64)
    } else if let Some(d) = raw.strip_suffix('d') {
        (d, 86_400_000_i64)
    } else {
        (raw, 1_i64)
    };
    let value = digits
        .parse::<i64>()
        .map_err(|_| format!("invalid time spec `{raw}`: expected unix ms or a duration like `30s`, `10m`, `2h`, `7d`"))?;
    if unit_ms == 1 {
        return Ok(value);
    }
    let offset = value
        .checked_mul(unit_ms)
        .ok_or_else(|| format!("time spec `{raw}` is too large"))?;
    now_ms
        .checked_sub(offset)
        .ok_or_else(|| format!("time spec `{raw}` is too large"))
}
