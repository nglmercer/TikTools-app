//! Generic declarative UI nodes and actions.
//!
//! The node set stays domain-free: reusable primitives (text, form,
//! connection, list, select, range, checkbox, button, status) composed by
//! manifests. Domain panels live in isolated plugin views, never as
//! grammar nodes.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Localized `{ default, i18key }` metadata shared with manifests.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct LocalizedText {
    /// Fallback text shown when no translation resolves; non-empty, at most
    /// 1024 bytes.
    pub default: String,
    /// Translation key looked up first; at most 256 bytes, empty for none.
    #[serde(default)]
    pub i18key: String,
}

/// Static fallback option for `select` nodes.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SelectOption {
    /// Stored value written to the bound setting, at most 256 bytes.
    pub value: String,
    /// Text shown for this option.
    pub label: LocalizedText,
}

/// Closed set of generic node types. Never extended per-domain.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum PluginUiNodeType {
    /// Vertical container of child nodes.
    Stack,
    /// Framed container of child nodes.
    Card,
    /// Static localized text.
    Text,
    /// Settings form generated from a JSON schema and optional UI hints.
    Form,
    /// Dropdown bound to a setting, with static options or an option source.
    Select,
    /// Numeric slider bound to a setting.
    Range,
    /// Boolean toggle bound to a setting.
    Checkbox,
    /// Button that triggers one allowlisted action.
    Button,
    /// Polls a declared plugin action and renders its structured result.
    /// Generic action inspection primitive; not platform-specific.
    ActionStatus,
    /// List rendered from a declared option source.
    List,
    /// Localized status line with a tone.
    Status,
    /// Visual divider.
    Separator,
    /// Connection panel for the plugin's declared HTTP integration.
    Connection,
}

/// Allowlisted UI action descriptor. There is deliberately no generic
/// arbitrary-RPC action: every effect maps to one explicit host operation.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum PluginUiAction {
    /// Persist the plugin's settings.
    SaveSettings,
    /// Run a plugin action type declared in the manifest.
    PluginAction {
        /// Id of the declared action type: lowercase letters, digits, `.`, `_` and
        /// `-`, starting with a letter, at most 128 bytes.
        #[serde(rename = "actionType")]
        action_type: String,
        /// Plain-JSON configuration passed to the action.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        config: Option<Value>,
    },
    /// Reload a declared option source.
    RefreshSource {
        /// Name of the option source, at most 256 bytes.
        source: String,
    },
    /// Probe the plugin's declared HTTP connection.
    TestConnection,
    /// Open the host media picker.
    OpenMediaPicker {
        /// Free-form file-type hint, at most 128 bytes. The current frontend
        /// runtime does not apply it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        accept: Option<String>,
        /// `settings.<path>` binding that receives the chosen file's path, at most
        /// 128 bytes. Other binding scopes are ignored.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        target: Option<String>,
    },
}

/// One declarative UI node. Flattened struct (rather than an enum) so
/// unknown-future fields deserialize leniently while validation stays
/// strict per `node_type`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct PluginUiNode {
    /// Which kind of node this is (serialized as `type`).
    #[serde(rename = "type")]
    pub node_type: PluginUiNodeType,
    /// Stable node key exposed as `data-plugin-node` for host-scoped plugin
    /// styles and per-node state: a letter followed by letters, digits, `_` or
    /// `-`, at most 64 bytes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// Caption for the control.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<LocalizedText>,
    /// Heading for containers such as cards.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<LocalizedText>,
    /// Child nodes of a `stack` or `card` (1 to 32 entries, nested at most 8
    /// levels deep).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub children: Option<Vec<PluginUiNode>>,
    /// Content of a `text` or `status` node.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<LocalizedText>,
    /// JSON schema object describing a `form` node's fields.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schema: Option<Value>,
    /// Presentation hints object for a `form` node (serialized `uiHints`).
    #[serde(rename = "uiHints", default, skip_serializing_if = "Option::is_none")]
    pub ui_hints: Option<Value>,
    /// Setting or state the control reads and writes: `settings.<path>`,
    /// `local.<key>` or `source.<key>`. Expressions are not allowed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bind: Option<String>,
    /// Static options of a `select`, at most 256.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub options: Option<Vec<SelectOption>>,
    /// Name of the option source feeding a `select` or `list` (serialized
    /// `optionsFrom`), at most 256 bytes.
    #[serde(
        rename = "optionsFrom",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub options_from: Option<String>,
    /// Lower bound of a `range`; finite and not above `max`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min: Option<f64>,
    /// Upper bound of a `range`; finite.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,
    /// Increment of a `range`; finite and greater than zero.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub step: Option<f64>,
    /// Action a `button` triggers, or the plugin action an `action-status`
    /// node polls.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action: Option<PluginUiAction>,
    /// Button style: `primary` or `danger`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variant: Option<String>,
    /// Status colour: `info`, `ok` or `error`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tone: Option<String>,
    /// Refresh interval of an `action-status` node in milliseconds, 1000 to
    /// 60000 (serialized `pollMs`).
    #[serde(rename = "pollMs", default, skip_serializing_if = "Option::is_none")]
    pub poll_ms: Option<u64>,
    /// Local state key an `action-status` node stores its result under
    /// (serialized `stateKey`), same charset as `key`.
    #[serde(rename = "stateKey", default, skip_serializing_if = "Option::is_none")]
    pub state_key: Option<String>,
    /// Disables a `button` while a local binding holds one of a list of
    /// values: `{ "bind": "local.<key>", "values": [..] }` with 1 to 16
    /// entries (serialized `disabledWhen`).
    #[serde(
        rename = "disabledWhen",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub disabled_when: Option<Value>,
}
