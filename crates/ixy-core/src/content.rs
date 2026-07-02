//! Shared content-block mapping: a raw `content` JSON value → [`Block`]s.
//!
//! Both source normalizers use the same block shapes — the Anthropic content
//! model (`text` / `thinking` / `tool_use` / `tool_result`, anything else →
//! [`Block::Meta`]) — verified against both the Code JSONL and the Desktop export
//! in-trust-domain. This module is the one place that mapping lives so the two
//! normalizers cannot drift apart.

use crate::block::Block;

/// Maps a `content` value — a bare string (Code user prompts) or an array of
/// typed blocks (everything else) — to [`Block`]s.
pub(crate) fn blocks_from_content(value: &serde_json::Value) -> Vec<Block> {
    match value {
        serde_json::Value::String(text) => vec![Block::Text { text: text.clone() }],
        serde_json::Value::Array(items) => items.iter().map(block_from_value).collect(),
        other => vec![Block::Meta {
            kind: "content".to_string(),
            data: other.to_string(),
        }],
    }
}

/// Maps one content-array element to a [`Block`], preserving unknown block kinds
/// as [`Block::Meta`] (open-union posture).
pub(crate) fn block_from_value(value: &serde_json::Value) -> Block {
    match value.get("type").and_then(serde_json::Value::as_str) {
        Some("text") => Block::Text {
            text: string_field(value, "text"),
        },
        Some("thinking") => Block::Thinking {
            text: string_field(value, "thinking"),
        },
        Some("tool_use") => Block::ToolUse {
            name: string_field(value, "name"),
            input: json_field(value, "input"),
        },
        Some("tool_result") => Block::ToolResult {
            output: json_field(value, "content"),
        },
        other => Block::Meta {
            kind: other.unwrap_or_default().to_string(),
            data: value.to_string(),
        },
    }
}

fn string_field(value: &serde_json::Value, key: &str) -> String {
    value
        .get(key)
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default()
        .to_string()
}

/// Extracts a field that may be a JSON string or a nested value, verbatim.
fn json_field(value: &serde_json::Value, key: &str) -> String {
    match value.get(key) {
        Some(serde_json::Value::String(text)) => text.clone(),
        Some(other) => other.to_string(),
        None => String::new(),
    }
}
