//! Parameter structs for the action execution entry points.
//!
//! They carry the data an action is built from. Authority is deliberately
//! absent: every entry point still takes its `&ExecutionContext` as a separate
//! argument, so neither the definition nor the render input can imply it.

use serde_json::Value;
use std::collections::BTreeMap;

/// The action being run: its type id, its already-extracted `config` and the
/// full saved action value the approval is checked against.
#[derive(Clone, Copy)]
pub(crate) struct ActionDefinition<'a> {
    pub(crate) type_id: &'a str,
    pub(crate) config: &'a serde_json::Map<String, Value>,
    pub(crate) action: &'a Value,
}

/// What templates render from. `event` is untrusted event data and `globals`
/// are operator-trusted values; neither carries execution authority.
#[derive(Clone, Copy)]
pub(crate) struct ActionRenderInput<'a> {
    pub(crate) event: &'a Value,
    pub(crate) globals: &'a BTreeMap<String, String>,
}
