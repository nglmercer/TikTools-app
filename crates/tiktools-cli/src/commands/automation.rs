//! `automation` commands.

use serde_json::Value;
use tiktools_client::{ClientError, TikToolsClient};
use tiktools_control_api::modules::automation::{
    AutomationCreateParams, AutomationFireParams, AutomationGetParams, AutomationListParams,
    AutomationMatchParams, AutomationTestParams, AutomationUpdateParams,
};

use super::args::{flag_value, parse_json_value, positional, required_record, split_first};
use super::spec::{DomainSpec, VerbSpec};
use super::{result_value, CommandError};

pub enum Command {
    List {
        kind: String,
    },
    Context {
        event_type: Option<String>,
    },
    Get {
        id: String,
        kind: String,
    },
    Create {
        kind: String,
        record: Value,
    },
    Update {
        id: String,
        kind: String,
        record: Value,
    },
    Delete {
        id: String,
        kind: String,
    },
    Enable {
        id: String,
        kind: String,
    },
    Disable {
        id: String,
        kind: String,
    },
    Test {
        id: Option<String>,
        record: Option<Value>,
        kind: String,
        trigger: Option<String>,
        event: Option<Value>,
    },
    Fire {
        trigger: String,
        event: Option<Value>,
        record: Option<Value>,
    },
    Match {
        event: Value,
    },
}

const U_GET: &str = "automation get <id> [--kind event|action]";
const U_CREATE: &str = "automation create --record json [--kind event|action]";
const U_UPDATE: &str = "automation update <id> --record json [--kind event|action]";
const U_DELETE: &str = "automation delete <id> [--kind event|action]";
const U_ENABLE: &str = "automation enable <id> [--kind event|action]";
const U_DISABLE: &str = "automation disable <id> [--kind event|action]";

pub(crate) const SPEC: DomainSpec = DomainSpec {
    domain: "automation",
    summary: "event and action automation rules",
    verbs: &[
        VerbSpec::new("list", "automation list [--kind event|action|all]", "list automation rules"),
        VerbSpec::new("context", "automation context [--event-type t]", "template context available to rules"),
        VerbSpec::new("get", U_GET, "read one rule"),
        VerbSpec::new("create", U_CREATE, "create a rule"),
        VerbSpec::new("update", U_UPDATE, "update a rule"),
        VerbSpec::new("delete", U_DELETE, "delete a rule").destructive(),
        VerbSpec::new("enable", U_ENABLE, "enable a rule"),
        VerbSpec::new("disable", U_DISABLE, "disable a rule"),
        VerbSpec::new(
            "test",
            "automation test (--id <id> | --record json) [--kind event|action] [--trigger t] [--event json]",
            "dry-run a rule against a sample event",
        ),
        VerbSpec::new(
            "fire",
            "automation fire --trigger <type> [--event json] [--record json]",
            "fire a trigger manually",
        ),
        VerbSpec::new(
            "match",
            "automation match (--comment text [--user id] | --event json)",
            "explain which events would match, without executing",
        ),
    ],
};

pub fn parse(args: &[String]) -> Result<Command, CommandError> {
    let (verb, rest) = split_first(args, "automation <verb> ...")?;
    let kind = || flag_value(rest, "--kind").unwrap_or_else(|| "event".to_owned());
    match verb {
        "list" => Ok(Command::List {
            kind: flag_value(rest, "--kind").unwrap_or_else(|| "all".to_owned()),
        }),
        "context" => Ok(Command::Context {
            event_type: flag_value(rest, "--event-type"),
        }),
        "get" => Ok(Command::Get {
            id: positional(rest, 0, U_GET)?,
            kind: kind(),
        }),
        "create" => Ok(Command::Create {
            kind: kind(),
            record: required_record(rest, U_CREATE)?,
        }),
        "update" => Ok(Command::Update {
            id: positional(rest, 0, U_UPDATE)?,
            kind: kind(),
            record: required_record(rest, U_UPDATE)?,
        }),
        "delete" => Ok(Command::Delete {
            id: positional(rest, 0, U_DELETE)?,
            kind: kind(),
        }),
        "enable" => Ok(Command::Enable {
            id: positional(rest, 0, U_ENABLE)?,
            kind: kind(),
        }),
        "disable" => Ok(Command::Disable {
            id: positional(rest, 0, U_DISABLE)?,
            kind: kind(),
        }),
        "test" => {
            let id = flag_value(rest, "--id");
            let record = flag_value(rest, "--record")
                .map(|raw| parse_json_value(&raw))
                .transpose()?;
            if id.is_none() && record.is_none() {
                return Err("automation test needs --id <id> or --record json"
                    .to_owned()
                    .into());
            }
            Ok(Command::Test {
                id,
                record,
                kind: kind(),
                trigger: flag_value(rest, "--trigger"),
                event: flag_value(rest, "--event")
                    .map(|raw| parse_json_value(&raw))
                    .transpose()?,
            })
        }
        "fire" => {
            let trigger = flag_value(rest, "--trigger").ok_or_else(|| {
                "automation fire needs --trigger <event-type> (e.g. --trigger tiktok.gift)"
                    .to_owned()
            })?;
            let event = flag_value(rest, "--event")
                .map(|raw| parse_json_value(&raw))
                .transpose()?;
            let record = flag_value(rest, "--record")
                .map(|raw| parse_json_value(&raw))
                .transpose()?;
            Ok(Command::Fire {
                trigger,
                event,
                record,
            })
        }
        "match" => {
            let comment = flag_value(rest, "--comment");
            let event = flag_value(rest, "--event")
                .map(|raw| parse_json_value(&raw))
                .transpose()?;
            let event = match (comment, event) {
                (Some(_), Some(_)) => {
                    return Err("automation match takes --comment or --event, not both"
                        .to_owned()
                        .into())
                }
                (Some(comment), None) => {
                    let mut data = serde_json::Map::new();
                    data.insert("comment".to_owned(), Value::String(comment));
                    let mut envelope = serde_json::Map::new();
                    envelope.insert("type".to_owned(), Value::String("tiktok.chat".to_owned()));
                    envelope.insert("data".to_owned(), Value::Object(data));
                    if let Some(user) = flag_value(rest, "--user") {
                        let mut user_object = serde_json::Map::new();
                        user_object.insert("uniqueId".to_owned(), Value::String(user));
                        envelope.insert("user".to_owned(), Value::Object(user_object));
                    }
                    Value::Object(envelope)
                }
                (None, Some(event)) => event,
                (None, None) => {
                    return Err("automation match needs --comment <text> or --event json"
                        .to_owned()
                        .into())
                }
            };
            Ok(Command::Match { event })
        }
        other => Err(format!("unknown automation verb `{other}`").into()),
    }
}

pub async fn execute(client: &TikToolsClient, command: Command) -> Result<Value, ClientError> {
    match command {
        Command::List { kind } => result_value(
            client
                .automation_list(AutomationListParams { kind: Some(kind) })
                .await?,
        ),
        Command::Context { event_type } => {
            result_value(client.automation_context_for(event_type).await?)
        }
        Command::Get { id, kind } => result_value(
            client
                .automation_get(AutomationGetParams {
                    id,
                    kind: Some(kind),
                })
                .await?,
        ),
        Command::Create { kind, record } => result_value(
            client
                .automation_create(AutomationCreateParams {
                    kind: Some(kind),
                    record,
                })
                .await?,
        ),
        Command::Update { id, kind, record } => result_value(
            client
                .automation_update(AutomationUpdateParams {
                    id,
                    kind: Some(kind),
                    record,
                })
                .await?,
        ),
        Command::Delete { id, kind } => result_value(
            client
                .automation_delete(AutomationGetParams {
                    id,
                    kind: Some(kind),
                })
                .await?,
        ),
        Command::Enable { id, kind } => result_value(
            client
                .automation_enable(AutomationGetParams {
                    id,
                    kind: Some(kind),
                })
                .await?,
        ),
        Command::Disable { id, kind } => result_value(
            client
                .automation_disable(AutomationGetParams {
                    id,
                    kind: Some(kind),
                })
                .await?,
        ),
        Command::Test {
            id,
            record,
            kind,
            trigger,
            event,
        } => result_value(
            client
                .automation_test(AutomationTestParams {
                    id,
                    record,
                    kind: Some(kind),
                    trigger,
                    event,
                })
                .await?,
        ),
        Command::Fire {
            trigger,
            event,
            record,
        } => result_value(
            client
                .automation_fire(AutomationFireParams {
                    trigger,
                    event,
                    record,
                })
                .await?,
        ),
        Command::Match { event } => result_value(
            client
                .automation_match(AutomationMatchParams { event })
                .await?,
        ),
    }
}
