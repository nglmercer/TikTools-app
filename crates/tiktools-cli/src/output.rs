//! Human output (one line per item for lists; pretty JSON otherwise).

use serde_json::Value;

/// Prints the human rendering of a command result, one `println!` per line.
pub fn print_human(command: &str, result: Value) {
    for line in human_lines(command, &result) {
        println!("{line}");
    }
}

/// The lines [`print_human`] prints for `command`'s result. An entry can span
/// several physical lines (pretty JSON).
fn human_lines(command: &str, result: &Value) -> Vec<String> {
    match command {
        "plugin" => plugin_lines(result),
        "automation" => automation_lines(result),
        "points" => points_lines(result),
        "template" => template_lines(result),
        "system" => system_lines(result),
        "api-discover" => api_discover_lines(result),
        "api-schema" => api_schema_lines(result),
        "api-verify" => api_verify_lines(result),
        "workflow" => workflow_lines(result),
        _ => vec![json_line(result)],
    }
}

fn plugin_lines(result: &Value) -> Vec<String> {
    if let Some(plugins) = result.get("plugins").and_then(Value::as_array) {
        if plugins.is_empty() {
            return vec!["no plugins installed".to_owned()];
        }
        let mut lines = Vec::new();
        for plugin in plugins {
            let descriptor = plugin.get("descriptor");
            let id = descriptor
                .and_then(|descriptor| descriptor.get("id"))
                .and_then(Value::as_str)
                .or_else(|| plugin.get("id").and_then(Value::as_str))
                .unwrap_or("?");
            let version = descriptor
                .and_then(|descriptor| descriptor.get("version"))
                .and_then(Value::as_str)
                .unwrap_or("?");
            let mut flags = Vec::new();
            for (key, label) in [
                ("installed", "installed"),
                ("enabled", "enabled"),
                ("running", "running"),
                ("available", "available"),
            ] {
                if plugin.get(key).and_then(Value::as_bool) == Some(true) {
                    flags.push(label);
                }
            }
            lines.push(format!("{id} {version} [{}]", flags.join(",")));
        }
        return lines;
    }
    vec![json_line(result)]
}

fn automation_lines(result: &Value) -> Vec<String> {
    let events = result
        .get("events")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let actions = result
        .get("actions")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    if result.get("events").is_some() || result.get("actions").is_some() {
        let mut lines = Vec::new();
        for record in events.iter().chain(actions.iter()) {
            lines.push(enabled_line(record));
        }
        if events.is_empty() && actions.is_empty() {
            lines.push("no automations".to_owned());
        }
        return lines;
    }
    vec![json_line(result)]
}

/// `<id> <name> [enabled|disabled]`, the row shared by automations and workflows.
fn enabled_line(record: &Value) -> String {
    let id = record.get("id").and_then(Value::as_str).unwrap_or("?");
    let name = record.get("name").and_then(Value::as_str).unwrap_or("?");
    let enabled = record.get("enabled").and_then(Value::as_bool) == Some(true);
    format!(
        "{} {} [{}]",
        id,
        name,
        if enabled { "enabled" } else { "disabled" }
    )
}

fn points_lines(result: &Value) -> Vec<String> {
    if let Some(viewers) = result.get("viewers").and_then(Value::as_array) {
        if viewers.is_empty() {
            return vec!["no viewers yet".to_owned()];
        }
        let mut lines = Vec::new();
        for viewer in viewers {
            let id = viewer
                .get("uniqueId")
                .and_then(Value::as_str)
                .unwrap_or("?");
            let points = viewer
                .get("points")
                .and_then(Value::as_f64)
                .unwrap_or_default();
            let level = viewer.get("level").and_then(Value::as_u64).unwrap_or(1);
            lines.push(format!("{id}: {points} (level {level})"));
        }
        return lines;
    }
    vec![json_line(result)]
}

fn template_lines(result: &Value) -> Vec<String> {
    if let Some(templates) = result.get("templates").and_then(Value::as_array) {
        if templates.is_empty() {
            return vec!["no custom templates".to_owned()];
        }
        let mut lines = Vec::new();
        for template in templates {
            let id = template.get("id").and_then(Value::as_str).unwrap_or("?");
            let title = template.get("title").and_then(Value::as_str).unwrap_or("?");
            let trigger = template
                .get("trigger")
                .and_then(Value::as_str)
                .unwrap_or("?");
            lines.push(format!("{id} {title} [{trigger}]"));
        }
        return lines;
    }
    if let Some(imported) = result.get("imported").and_then(Value::as_array) {
        let mut lines = Vec::new();
        for entry in imported {
            let event = entry.get("event");
            let id = event
                .and_then(|event| event.get("id"))
                .and_then(Value::as_str)
                .unwrap_or("?");
            let name = event
                .and_then(|event| event.get("name"))
                .and_then(Value::as_str)
                .unwrap_or("?");
            let actions = entry
                .get("actions")
                .and_then(Value::as_array)
                .map(Vec::len)
                .unwrap_or(0);
            lines.push(format!("created event {id} {name} (+{actions} action(s))"));
        }
        if result.get("savedToGallery").and_then(Value::as_bool) == Some(true) {
            lines.push("saved to template gallery".to_owned());
        }
        return lines;
    }
    if let Some(path) = result.get("path").and_then(Value::as_str) {
        let mut lines = vec![format!("wrote {path}")];
        // Profile exports drop events with no resolvable actions (the
        // profile shape cannot represent them): surface exactly which ones
        // instead of letting the operator trust an incomplete backup.
        let skipped = result.get("skipped").and_then(Value::as_u64).unwrap_or(0);
        if skipped > 0 {
            lines.push(format!(
                "warning: {skipped} event{} NOT exported (no resolvable actions):",
                if skipped == 1 { "" } else { "s" }
            ));
            if let Some(entries) = result.get("skippedEvents").and_then(Value::as_array) {
                for entry in entries {
                    let name = entry.get("name").and_then(Value::as_str).unwrap_or("?");
                    let id = entry.get("id").and_then(Value::as_str).unwrap_or("?");
                    lines.push(format!("  - {name} ({id})"));
                }
            }
        }
        return lines;
    }
    if let Some(deleted) = result.get("deleted").and_then(Value::as_str) {
        return vec![format!("deleted {deleted}")];
    }
    vec![json_line(result)]
}

fn system_lines(result: &Value) -> Vec<String> {
    if let Some(checks) = result.get("checks").and_then(Value::as_array) {
        let mut lines = vec![format!(
            "doctor ok: {}",
            result.get("ok").and_then(Value::as_bool) == Some(true)
        )];
        for check in checks {
            let id = check.get("id").and_then(Value::as_str).unwrap_or("?");
            let status = check.get("status").and_then(Value::as_str).unwrap_or("?");
            let message = check.get("message").and_then(Value::as_str).unwrap_or("");
            if message.is_empty() {
                lines.push(format!("  [{status}] {id}"));
            } else {
                lines.push(format!("  [{status}] {id}: {message}"));
            }
        }
        return lines;
    }
    vec![json_line(result)]
}

/// `<name> - <description>` plus the `[writes, destructive, desktop-only]` flags.
fn method_line(method: &Value) -> String {
    let name = method.get("name").and_then(Value::as_str).unwrap_or("?");
    let description = method
        .get("description")
        .and_then(Value::as_str)
        .unwrap_or("");
    let mut flags = Vec::new();
    if method.get("sideEffect").and_then(Value::as_bool) == Some(true) {
        flags.push("writes");
    }
    if method.get("destructive").and_then(Value::as_bool) == Some(true) {
        flags.push("destructive");
    }
    if method.get("requiresDesktop").and_then(Value::as_bool) == Some(true) {
        flags.push("desktop-only");
    }
    if flags.is_empty() {
        format!("{name} - {description}")
    } else {
        format!("{name} - {description} [{}]", flags.join(", "))
    }
}

fn api_discover_lines(result: &Value) -> Vec<String> {
    if let Some(methods) = result.get("methods").and_then(Value::as_array) {
        return methods.iter().map(method_line).collect();
    }
    vec![json_line(result)]
}

fn api_schema_lines(result: &Value) -> Vec<String> {
    vec![
        method_line(result),
        "params:".to_owned(),
        json_line(result.get("paramsSchema").unwrap_or(&Value::Null)),
        "result:".to_owned(),
        json_line(result.get("resultSchema").unwrap_or(&Value::Null)),
    ]
}

fn api_verify_lines(result: &Value) -> Vec<String> {
    let mut lines = Vec::new();
    if let Some(coverage) = result.get("coverage") {
        let live = coverage.get("live").and_then(Value::as_u64).unwrap_or(0);
        if coverage.get("ok").and_then(Value::as_bool) == Some(true) {
            lines.push(format!("coverage: ok ({live} methods, host == client)"));
        } else {
            let compiled = coverage
                .get("compiled")
                .and_then(Value::as_u64)
                .unwrap_or(0);
            lines.push(format!(
                "coverage: MISMATCH (live {live}, compiled {compiled})"
            ));
            lines.extend(names_line("host-only", coverage.get("missing")));
            lines.extend(names_line("client-only", coverage.get("extra")));
        }
    }
    if let Some(smoke) = result.get("smoke") {
        let passed = smoke.get("passed").and_then(Value::as_u64).unwrap_or(0);
        let failed = smoke.get("failed").and_then(Value::as_u64).unwrap_or(0);
        lines.push(format!("smoke: {passed} passed, {failed} failed"));
        if let Some(results) = smoke.get("results").and_then(Value::as_array) {
            for entry in results {
                let method = entry.get("method").and_then(Value::as_str).unwrap_or("?");
                if entry.get("ok").and_then(Value::as_bool) == Some(true) {
                    lines.push(format!("  ok {method}"));
                } else {
                    let code = entry.get("code").and_then(Value::as_str).unwrap_or("error");
                    let message = entry
                        .get("message")
                        .and_then(Value::as_str)
                        .unwrap_or("request failed");
                    lines.push(format!("  FAIL {method} [{code}] {message}"));
                }
            }
        }
    }
    if result.get("ok").and_then(Value::as_bool) == Some(true) {
        lines.push("verify: ok".to_owned());
    } else {
        lines.push("verify: FAILED".to_owned());
    }
    lines
}

fn workflow_lines(result: &Value) -> Vec<String> {
    if let Some(workflows) = result.get("workflows").and_then(Value::as_array) {
        if workflows.is_empty() {
            return vec!["no workflows".to_owned()];
        }
        return workflows.iter().map(enabled_line).collect();
    }
    vec![json_line(result)]
}

/// `  <label>: a, b` for a non-empty list of names, nothing otherwise.
fn names_line(label: &str, names: Option<&Value>) -> Option<String> {
    let names: Vec<&str> = names
        .and_then(Value::as_array)
        .map(|names| names.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    (!names.is_empty()).then(|| format!("  {label}: {}", names.join(", ")))
}

fn json_line(value: &Value) -> String {
    serde_json::to_string_pretty(value).unwrap_or_default()
}

/// Placeholder for redacted secrets. Matches the host's
/// `SECRET_SETTING_PLACEHOLDER` so CLI-redacted and host-redacted output
/// look identical.
pub const REDACTED: &str = "••••••••";

/// JSON keys treated as secrets, normalized (lowercase, `-`/`_` removed):
/// `sessionCookie`, `SESSION_COOKIE`, `api-key`, and `apiKey` all match.
const SECRET_FIELDS: &[&str] = &[
    "password",
    "passwd",
    "secret",
    "token",
    "sessioncookie",
    "cookie",
    "authorization",
    "apikey",
    "apitoken",
    "accesstoken",
    "refreshtoken",
    "clientsecret",
    "privatekey",
    "credentials",
];

fn is_secret_key(key: &str) -> bool {
    let normalized: String = key
        .to_ascii_lowercase()
        .chars()
        .filter(|character| *character != '_' && *character != '-')
        .collect();
    SECRET_FIELDS.contains(&normalized.as_str())
}

/// Recursively replaces every secret value with [`REDACTED`]. Objects,
/// arrays, and nested values are all walked; non-string secrets (numbers,
/// nested objects) are replaced wholesale.
pub fn redact_secrets(value: Value) -> Value {
    match value {
        Value::Object(object) => {
            let local_secret = object.get("type").and_then(Value::as_str) == Some("secret");
            Value::Object(
                object
                    .into_iter()
                    .map(|(key, val)| {
                        if is_secret_key(&key) || (local_secret && key == "value") {
                            (key, Value::String(REDACTED.to_owned()))
                        } else {
                            (key, redact_secrets(val))
                        }
                    })
                    .collect(),
            )
        }
        Value::Array(items) => Value::Array(items.into_iter().map(redact_secrets).collect()),
        scalar => scalar,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn plugin_list_prints_one_line_per_plugin_with_its_flags() {
        let result = json!({"plugins": [
            {
                "descriptor": {"id": "a.b", "version": "1.0.0"},
                "installed": true,
                "enabled": false,
                "running": true,
                "available": true
            },
            {"id": "plain", "installed": false}
        ]});
        assert_eq!(
            human_lines("plugin", &result),
            ["a.b 1.0.0 [installed,running,available]", "plain ? []"]
        );
        assert_eq!(
            human_lines("plugin", &json!({"plugins": []})),
            ["no plugins installed"]
        );
    }

    #[test]
    fn automation_and_workflow_lists_mark_each_row_enabled_or_disabled() {
        let automation = json!({
            "events": [{"id": "e1", "name": "Ev", "enabled": true}],
            "actions": [{"id": "a1", "name": "Ac", "enabled": false}, {}]
        });
        assert_eq!(
            human_lines("automation", &automation),
            ["e1 Ev [enabled]", "a1 Ac [disabled]", "? ? [disabled]"]
        );
        assert_eq!(
            human_lines("automation", &json!({"events": [], "actions": []})),
            ["no automations"]
        );
        assert_eq!(
            human_lines(
                "workflow",
                &json!({"workflows": [{"id": "w", "name": "W", "enabled": true}]})
            ),
            ["w W [enabled]"]
        );
        assert_eq!(
            human_lines("workflow", &json!({"workflows": []})),
            ["no workflows"]
        );
    }

    #[test]
    fn points_and_template_lists_fall_back_to_placeholders_for_missing_fields() {
        let points = json!({"viewers": [{"uniqueId": "u", "points": 12.5, "level": 3}, {}]});
        assert_eq!(
            human_lines("points", &points),
            ["u: 12.5 (level 3)", "?: 0 (level 1)"]
        );
        assert_eq!(
            human_lines("points", &json!({"viewers": []})),
            ["no viewers yet"]
        );
        let templates =
            json!({"templates": [{"id": "t", "title": "T", "trigger": "tiktok.chat"}, {}]});
        assert_eq!(
            human_lines("template", &templates),
            ["t T [tiktok.chat]", "? ? [?]"]
        );
        assert_eq!(
            human_lines("template", &json!({"templates": []})),
            ["no custom templates"]
        );
    }

    #[test]
    fn template_results_report_imports_files_and_deletions() {
        let imported = json!({
            "imported": [{"event": {"id": "e", "name": "N"}, "actions": [1, 2]}, {}],
            "savedToGallery": true
        });
        assert_eq!(
            human_lines("template", &imported),
            [
                "created event e N (+2 action(s))",
                "created event ? ? (+0 action(s))",
                "saved to template gallery"
            ]
        );
        assert_eq!(
            human_lines("template", &json!({"path": "/tmp/x"})),
            ["wrote /tmp/x"]
        );
        assert_eq!(
            human_lines("template", &json!({"deleted": "tpl"})),
            ["deleted tpl"]
        );
    }

    #[test]
    fn doctor_checks_print_status_and_optional_message() {
        let result = json!({"ok": true, "checks": [
            {"id": "a", "status": "ok", "message": ""},
            {"id": "b", "status": "warn", "message": "hmm"}
        ]});
        assert_eq!(
            human_lines("system", &result),
            ["doctor ok: true", "  [ok] a", "  [warn] b: hmm"]
        );
    }

    #[test]
    fn api_discovery_and_schema_flag_writing_destructive_and_desktop_methods() {
        let methods = json!({"methods": [
            {"name": "m.a", "description": "d"},
            {
                "name": "m.b",
                "description": "d",
                "sideEffect": true,
                "destructive": true,
                "requiresDesktop": true
            }
        ]});
        assert_eq!(
            human_lines("api-discover", &methods),
            ["m.a - d", "m.b - d [writes, destructive, desktop-only]"]
        );
        let schema = json!({
            "name": "m",
            "description": "d",
            "sideEffect": true,
            "paramsSchema": {"type": "object"},
            "resultSchema": null
        });
        assert_eq!(
            human_lines("api-schema", &schema),
            [
                "m - d [writes]".to_owned(),
                "params:".to_owned(),
                serde_json::to_string_pretty(&json!({"type": "object"})).unwrap(),
                "result:".to_owned(),
                "null".to_owned()
            ]
        );
    }

    #[test]
    fn api_verify_reports_coverage_smoke_results_and_the_overall_verdict() {
        let result = json!({
            "ok": false,
            "coverage": {
                "ok": false,
                "live": 10,
                "compiled": 9,
                "missing": ["a", "b"],
                "extra": ["c"]
            },
            "smoke": {"passed": 1, "failed": 2, "results": [
                {"method": "x", "ok": true},
                {"method": "y", "ok": false, "code": "bad", "message": "boom"},
                {}
            ]}
        });
        assert_eq!(
            human_lines("api-verify", &result),
            [
                "coverage: MISMATCH (live 10, compiled 9)",
                "  host-only: a, b",
                "  client-only: c",
                "smoke: 1 passed, 2 failed",
                "  ok x",
                "  FAIL y [bad] boom",
                "  FAIL ? [error] request failed",
                "verify: FAILED"
            ]
        );
        assert_eq!(
            human_lines(
                "api-verify",
                &json!({"ok": true, "coverage": {"ok": true, "live": 10}})
            ),
            ["coverage: ok (10 methods, host == client)", "verify: ok"]
        );
    }

    #[test]
    fn unrecognised_results_print_as_pretty_json() {
        let value = json!({"a": [1, {"b": null}]});
        let pretty = serde_json::to_string_pretty(&value).unwrap();
        for command in ["api-call", "unknown"] {
            assert_eq!(human_lines(command, &value), std::slice::from_ref(&pretty));
        }
        for command in [
            "plugin",
            "automation",
            "points",
            "template",
            "system",
            "workflow",
        ] {
            assert_eq!(
                human_lines(command, &value),
                std::slice::from_ref(&pretty),
                "{command}"
            );
        }
    }

    #[test]
    fn typed_local_secrets_are_redacted_even_with_an_ordinary_variable_name() {
        let value = json!({"variables":{"ordinary":{"type":"secret","value":"local-private-test"},"public":{"type":"text","value":"hello"}}});
        let redacted = redact_secrets(value);
        assert_eq!(redacted["variables"]["ordinary"]["type"], "secret");
        assert_eq!(redacted["variables"]["ordinary"]["value"], REDACTED);
        assert_eq!(redacted["variables"]["public"]["value"], "hello");
    }

    #[test]
    fn redacts_top_level_and_nested_secrets() {
        let value = json!({
            "uniqueId": "someone",
            "sessionCookie": "sessions-stay-secret",
            "nested": {"password": "hunter2", "level": 3},
            "tokens": [{"apiToken": "abc"}, {"kind": "x"}],
        });
        let redacted = redact_secrets(value);
        assert_eq!(redacted["uniqueId"], "someone");
        assert_eq!(redacted["sessionCookie"], REDACTED);
        assert_eq!(redacted["nested"]["password"], REDACTED);
        assert_eq!(redacted["nested"]["level"], 3);
        assert_eq!(redacted["tokens"][0]["apiToken"], REDACTED);
        assert_eq!(redacted["tokens"][1]["kind"], "x");
    }

    #[test]
    fn secret_matching_ignores_case_and_separators() {
        let value = json!({
            "SESSION_COOKIE": "a",
            "Api-Key": "b",
            "accesstoken": "c",
            "nickname": "not-a-secret",
        });
        let redacted = redact_secrets(value);
        assert_eq!(redacted["SESSION_COOKIE"], REDACTED);
        assert_eq!(redacted["Api-Key"], REDACTED);
        assert_eq!(redacted["accesstoken"], REDACTED);
        assert_eq!(redacted["nickname"], "not-a-secret");
    }

    #[test]
    fn replaces_non_string_secrets_wholesale() {
        let value = json!({"credentials": {"user": "u", "pass": "p"}, "count": 2});
        let redacted = redact_secrets(value);
        assert_eq!(redacted["credentials"], REDACTED);
        assert_eq!(redacted["count"], 2);
    }
}
