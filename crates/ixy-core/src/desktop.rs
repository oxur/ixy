//! The Claude Desktop normalizer: an export conversation → a `Vec` of
//! [`NormalizedMessage`]s.
//!
//! The symmetric partner to [`crate::code`]. Desktop is **conversation-centric**
//! (a whole conversation, with its `chat_messages[]`, is one unit — the
//! session-assembly seam), whereas Code is per-record. Deserialization takes the
//! same **open-union** posture (corpus-map §2b): unknown fields ignored, absent
//! optional fields tolerated.
//!
//! Shapes confirmed in-trust-domain against the mounted export: `sender` ∈
//! {`human`, `assistant`} (no `system`/`tool`); roots use the constant
//! [`SENTINEL_ROOT`] parent (never null); `attachments`/`files` are per-message
//! array fields (not separate records), so every message is
//! [`Authored`](crate::MessageKind::Authored) — Desktop yields no `Context`/`Event`.

use std::collections::HashMap;

use serde::Deserialize;

use crate::block::Block;
use crate::content::blocks_from_content;
use crate::error::NormalizeError;
use crate::ids::{AccountId, BranchId, Locator, MessageId, SessionId};
use crate::message::NormalizedMessage;
use crate::provenance::Provenance;
use crate::raw_ref::RawRef;
use crate::taxonomy::{Role, Source};
use crate::thread::Thread;

/// The constant `parent_message_uuid` Desktop roots use instead of `null`
/// (confirmed in-trust-domain; slice02 found zero null parents).
pub const SENTINEL_ROOT: &str = "00000000-0000-4000-8000-000000000000";

/// Normalizes one Claude Desktop export **conversation** into its messages.
///
/// Every message becomes an [`Authored`](crate::MessageKind::Authored)
/// [`NormalizedMessage`]; `attachments`/`files` are folded in as
/// [`Block::Meta`] blocks within their turn. Threading is resolved across the
/// whole conversation (the session-assembly seam): [`SENTINEL_ROOT`] parents
/// become [`Thread::root`], and a message whose parent has more than one child
/// is tagged as a branch head (edits/regenerations fork the tree). **All**
/// branch messages are kept — canonical-path selection is deferred to arc03.
///
/// # Errors
///
/// Returns [`NormalizeError`] if `json` is not a valid conversation, if the
/// conversation or a message is missing a required field (`uuid`, `created_at`),
/// if a timestamp fails to parse, or if an identifier is invalid.
pub fn normalize_desktop_conversation(
    json: &str,
) -> Result<Vec<NormalizedMessage>, NormalizeError> {
    let RawConversation {
        uuid,
        account,
        chat_messages,
    } = serde_json::from_str(json)?;

    let conversation_uuid = uuid
        .as_deref()
        .ok_or(NormalizeError::MissingField { field: "uuid" })?;
    let account = account.and_then(|a| a.uuid);
    let messages = chat_messages.unwrap_or_default();

    // Session-assembly pre-pass: count children per parent so a message can tell
    // whether its parent is a fork point (a parent with more than one child).
    let mut child_counts: HashMap<&str, usize> = HashMap::new();
    for message in &messages {
        if let Some(parent) = message.parent_message_uuid.as_deref()
            && !is_sentinel(parent)
        {
            *child_counts.entry(parent).or_default() += 1;
        }
    }

    let mut normalized = Vec::with_capacity(messages.len());
    for message in &messages {
        normalized.push(desktop_message(
            message,
            conversation_uuid,
            account.as_deref(),
            &child_counts,
        )?);
    }
    Ok(normalized)
}

fn desktop_message(
    message: &RawMessage,
    conversation_uuid: &str,
    account: Option<&str>,
    child_counts: &HashMap<&str, usize>,
) -> Result<NormalizedMessage, NormalizeError> {
    let uuid = message
        .uuid
        .as_deref()
        .ok_or(NormalizeError::MissingField { field: "uuid" })?;
    let id = MessageId::new(uuid)?;

    let mut provenance = Provenance::new(SessionId::new(conversation_uuid)?);
    if let Some(account) = account {
        provenance = provenance.with_account(AccountId::new(account)?);
    }
    // Desktop supplies no model / cwd / version / machine / config-root.

    let created: jiff::Timestamp = message
        .created_at
        .as_deref()
        .ok_or(NormalizeError::MissingField {
            field: "created_at",
        })?
        .parse()?;

    let locator = Locator::new(format!("conversations.json#{conversation_uuid}/{uuid}"))?;
    let raw_ref = RawRef::new(Source::Desktop, locator);

    let mut normalized = NormalizedMessage::new(
        id,
        provenance,
        role_of(message.sender.as_deref()),
        blocks_of(message),
        thread_of(message.parent_message_uuid.as_deref(), uuid, child_counts)?,
        created,
        raw_ref,
    );
    // Desktop distinguishes edit time; `new` defaulted `updated = created`.
    if let Some(updated) = &message.updated_at {
        normalized = normalized.with_updated(updated.parse()?);
    }
    // Desktop turns are authored — `new` already defaults to `Authored`.
    Ok(normalized)
}

/// `sender` → [`Role`]. The set is empirically closed to {`human`, `assistant`};
/// anything else (or absent) tolerantly maps to [`Role::Human`].
fn role_of(sender: Option<&str>) -> Role {
    match sender {
        Some("assistant") => Role::Assistant,
        _ => Role::Human,
    }
}

/// Content blocks (shared mapper) followed by one [`Block::Meta`] per attachment
/// and per file — injected context kept *within* the authored turn.
fn blocks_of(message: &RawMessage) -> Vec<Block> {
    let mut blocks = message
        .content
        .as_ref()
        .map(blocks_from_content)
        .unwrap_or_default();
    for attachment in message.attachments.iter().flatten() {
        blocks.push(Block::Meta {
            kind: "attachment".to_string(),
            data: attachment.to_string(),
        });
    }
    for file in message.files.iter().flatten() {
        blocks.push(Block::Meta {
            kind: "file".to_string(),
            data: file.to_string(),
        });
    }
    blocks
}

/// Threading with sentinel-root detection and branch tagging. A [`SENTINEL_ROOT`]
/// (or absent) parent is a root; otherwise a child — tagged as a branch head
/// (with the message's own uuid as the [`BranchId`]) when the parent forks.
fn thread_of(
    parent_uuid: Option<&str>,
    uuid: &str,
    child_counts: &HashMap<&str, usize>,
) -> Result<Thread, NormalizeError> {
    match parent_uuid {
        None => Ok(Thread::root()),
        Some(parent) if is_sentinel(parent) => Ok(Thread::root()),
        Some(parent) => {
            let parent_id = MessageId::new(parent)?;
            if child_counts.get(parent).copied().unwrap_or(0) > 1 {
                Ok(Thread::child_on_branch(parent_id, BranchId::new(uuid)?))
            } else {
                Ok(Thread::child(parent_id))
            }
        }
    }
}

fn is_sentinel(parent: &str) -> bool {
    parent == SENTINEL_ROOT
}

/// A raw Desktop conversation. All fields optional; unknown fields ignored.
#[derive(Debug, Deserialize)]
struct RawConversation {
    uuid: Option<String>,
    account: Option<RawAccount>,
    chat_messages: Option<Vec<RawMessage>>,
}

#[derive(Debug, Deserialize)]
struct RawAccount {
    uuid: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RawMessage {
    uuid: Option<String>,
    parent_message_uuid: Option<String>,
    sender: Option<String>,
    content: Option<serde_json::Value>,
    attachments: Option<Vec<serde_json::Value>>,
    files: Option<Vec<serde_json::Value>>,
    created_at: Option<String>,
    updated_at: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::taxonomy::MessageKind;

    // Synthetic conversation: sentinel root; a fork under `m-a` (children `m-b1`,
    // `m-b2` — an edit); `m-b1` carries an attachment + a file and was edited
    // (updated_at != created_at).
    const CONV: &str = r#"{
      "uuid":"conv-1",
      "account":{"uuid":"acct-1"},
      "created_at":"2026-06-01T00:00:00Z",
      "updated_at":"2026-06-01T01:00:00Z",
      "chat_messages":[
        {"uuid":"m-root","parent_message_uuid":"00000000-0000-4000-8000-000000000000","sender":"human","content":[{"type":"text","text":"hi"}],"attachments":[],"files":[],"created_at":"2026-06-01T00:00:00Z","updated_at":"2026-06-01T00:00:00Z"},
        {"uuid":"m-a","parent_message_uuid":"m-root","sender":"assistant","content":[{"type":"thinking","thinking":"hmm"},{"type":"text","text":"hello"},{"type":"tool_use","name":"web_search","input":{"q":"x"}},{"type":"tool_result","content":"result"},{"type":"token_budget","remaining":5}],"attachments":[],"files":[],"created_at":"2026-06-01T00:01:00Z","updated_at":"2026-06-01T00:01:00Z"},
        {"uuid":"m-b1","parent_message_uuid":"m-a","sender":"human","content":[{"type":"text","text":"edit one"}],"attachments":[{"file_name":"a.txt","file_type":"text/plain"}],"files":[{"file_name":"f.bin","file_uuid":"fu-1"}],"created_at":"2026-06-01T00:02:00Z","updated_at":"2026-06-01T00:05:00Z"},
        {"uuid":"m-b2","parent_message_uuid":"m-a","sender":"human","content":[{"type":"text","text":"edit two"}],"attachments":[],"files":[],"created_at":"2026-06-01T00:03:00Z","updated_at":"2026-06-01T00:03:00Z"}
      ]
    }"#;

    fn norm(json: &str) -> Vec<NormalizedMessage> {
        normalize_desktop_conversation(json).unwrap()
    }

    fn by_id<'a>(msgs: &'a [NormalizedMessage], id: &str) -> &'a NormalizedMessage {
        msgs.iter().find(|m| m.id().as_str() == id).unwrap()
    }

    #[test]
    fn dt_deser_tolerates_unknown_and_absent_fields() {
        let json = r#"{"uuid":"c","futureField":9,"chat_messages":[
            {"uuid":"m","parent_message_uuid":"00000000-0000-4000-8000-000000000000","sender":"human","content":[{"type":"text","text":"x"}],"created_at":"2026-06-01T00:00:00Z","brandNew":true}
        ]}"#;
        let msgs = norm(json);
        assert_eq!(msgs.len(), 1);
        // absent updated_at → updated defaults to created.
        assert_eq!(msgs[0].created(), msgs[0].updated());
    }

    #[test]
    fn dt_role_maps_sender() {
        let msgs = norm(CONV);
        assert_eq!(by_id(&msgs, "m-root").role(), Role::Human);
        assert_eq!(by_id(&msgs, "m-a").role(), Role::Assistant);
    }

    #[test]
    fn dt_blocks_content_and_attachments() {
        let msgs = norm(CONV);
        // m-a: 5 content blocks mapped (token_budget → Meta).
        let a = by_id(&msgs, "m-a").blocks();
        assert_eq!(a.len(), 5);
        assert!(matches!(&a[0], Block::Thinking { text } if text == "hmm"));
        assert!(matches!(&a[2], Block::ToolUse { name, .. } if name == "web_search"));
        assert!(matches!(&a[4], Block::Meta { kind, .. } if kind == "token_budget"));

        // m-b1: 1 text block + attachment Meta + file Meta, all within the turn.
        let b1 = by_id(&msgs, "m-b1").blocks();
        assert_eq!(b1.len(), 3);
        assert!(matches!(&b1[0], Block::Text { text } if text == "edit one"));
        assert!(matches!(&b1[1], Block::Meta { kind, .. } if kind == "attachment"));
        assert!(matches!(&b1[2], Block::Meta { kind, .. } if kind == "file"));
    }

    #[test]
    fn dt_provenance_account_and_anchor() {
        let msgs = norm(CONV);
        let prov = by_id(&msgs, "m-root").provenance().clone();
        assert_eq!(prov.session_or_conversation().as_str(), "conv-1");
        assert_eq!(prov.account().map(AccountId::as_str), Some("acct-1"));
        assert!(prov.model().is_none(), "Desktop has no model");
        assert!(prov.project_cwd().is_none(), "Desktop has no cwd");
        assert!(prov.machine().is_none(), "export is app-independent");
    }

    #[test]
    fn dt_timestamp_created_updated() {
        let msgs = norm(CONV);
        // m-b1 was edited: updated_at != created_at.
        let b1 = by_id(&msgs, "m-b1");
        assert_eq!(b1.created(), "2026-06-01T00:02:00Z".parse().unwrap());
        assert_eq!(b1.updated(), "2026-06-01T00:05:00Z".parse().unwrap());
        assert_ne!(b1.created(), b1.updated());

        // Bad timestamp → error; missing created_at → MissingField.
        let bad =
            r#"{"uuid":"c","chat_messages":[{"uuid":"m","sender":"human","created_at":"nope"}]}"#;
        assert!(matches!(
            normalize_desktop_conversation(bad),
            Err(NormalizeError::Timestamp(_))
        ));
        let missing = r#"{"uuid":"c","chat_messages":[{"uuid":"m","sender":"human"}]}"#;
        assert!(matches!(
            normalize_desktop_conversation(missing),
            Err(NormalizeError::MissingField {
                field: "created_at"
            })
        ));
    }

    #[test]
    fn dt_thread_sentinel_root_and_branches() {
        let msgs = norm(CONV);
        // Sentinel parent → root.
        assert!(by_id(&msgs, "m-root").thread().is_root());
        // Single-child parent → plain child, no branch.
        let a = by_id(&msgs, "m-a");
        assert!(!a.thread().is_root());
        assert_eq!(
            a.thread().parent_id().map(MessageId::as_str),
            Some("m-root")
        );
        assert!(a.thread().branch().is_none());
        // Fork: m-a has two children → both are branch heads, tagged by their uuid.
        let b1 = by_id(&msgs, "m-b1");
        assert_eq!(b1.thread().parent_id().map(MessageId::as_str), Some("m-a"));
        assert_eq!(b1.thread().branch().map(BranchId::as_str), Some("m-b1"));
        assert_eq!(
            by_id(&msgs, "m-b2").thread().branch().map(BranchId::as_str),
            Some("m-b2")
        );
    }

    #[test]
    fn dt_kind_all_authored() {
        let msgs = norm(CONV);
        assert_eq!(msgs.len(), 4);
        for m in &msgs {
            assert_eq!(
                m.kind(),
                MessageKind::Authored,
                "Desktop turns are authored"
            );
        }
    }

    #[test]
    fn dt_raw_ref_desktop_on_every_message() {
        let msgs = norm(CONV);
        for m in &msgs {
            assert_eq!(m.raw_ref().source(), Source::Desktop);
        }
        assert_eq!(
            by_id(&msgs, "m-a").raw_ref().locator().as_str(),
            "conversations.json#conv-1/m-a"
        );
    }
}
