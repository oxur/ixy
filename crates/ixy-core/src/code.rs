//! The Claude Code normalizer: one raw JSONL record → a [`NormalizedMessage`]
//! (for the four envelope types) or a classified [`CodeSidecar`] (for the nine
//! session-state sidecar types).
//!
//! Deserialization takes an **open-union** posture (corpus-map §2a): the Code
//! schema drifts across 10+ CLI versions, so unknown fields are ignored and
//! absent optional fields are tolerated — a record is never rejected for a field
//! that moved or is new. Every one of the 13 record types is dispositioned; the
//! match is exhaustive, so a new type cannot be silently dropped.

use std::collections::HashMap;
use std::path::PathBuf;

use serde::Deserialize;

use crate::block::Block;
use crate::error::NormalizeError;
use crate::ids::{Locator, MachineId, MessageId, ModelId, SessionId};
use crate::message::NormalizedMessage;
use crate::provenance::Provenance;
use crate::raw_ref::RawRef;
use crate::taxonomy::{MessageKind, Role, Source};
use crate::thread::Thread;

/// Ambient facts about a Code record that live *outside* the record itself: the
/// config root its session file was found under, the machine the corpus was
/// collected on, the bedrock file that anchors the [`RawRef`] locator, and the
/// session's compaction bridges (see [`collect_compaction_bridges`]).
///
/// Because compaction re-homing needs to see a *different* record than the one
/// being normalized (the boundary that a post-compaction message points at),
/// the normalizer is per-record but takes this session-scoped context. Build
/// the bridge map with a pre-pass over the session's lines; the other fields are
/// per-file. Use `..Default::default()` so future fields don't break call sites.
#[derive(Debug, Clone, Default)]
pub struct CodeContext {
    /// The `~/.claude*` config root the record's session file lives under.
    pub config_root: Option<PathBuf>,
    /// The machine/host the corpus was collected on.
    pub machine: Option<MachineId>,
    /// A stable identifier for the bedrock file, used as the locator prefix
    /// (e.g. the session file path). The record `uuid` is appended per message.
    pub source_file: String,
    /// Map from a bridging record's `uuid` (a `compact_boundary`) to the
    /// `logicalParentUuid` it bridges to (the pre-compaction tail). Empty when
    /// the session has no compaction. Populate via [`collect_compaction_bridges`].
    pub compaction_bridges: HashMap<String, String>,
}

/// The result of normalizing one Code record.
#[derive(Debug)]
#[non_exhaustive]
pub enum CodeOutcome {
    /// An envelope record (`assistant`/`user`/`attachment`/`system`) became a
    /// normalized message.
    Message(Box<NormalizedMessage>),
    /// A sidecar record — session/UI state, not a conversation message.
    Sidecar(CodeSidecar),
}

/// A Code sidecar record, classified by what it carries.
///
/// None of these are conversation messages; each variant names a disposition so
/// that no record type is silently dropped (corpus-map §2a lists nine sidecars).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum CodeSidecar {
    /// A session title (`ai-title` or `custom-title`).
    Title(String),
    /// The last-prompt marker (`last-prompt`).
    LastPrompt(String),
    /// A sub-agent name (`agent-name`).
    AgentName(String),
    /// A pull-request association (`pr-link`).
    PrLink(String),
    /// Transient session/UI state deliberately not retained (`permission-mode`,
    /// `mode`, `queue-operation`, `file-history-snapshot`).
    TransientState {
        /// The source record `type`.
        record_type: &'static str,
    },
    /// A record whose `type` this build does not recognize (forward-compat).
    UnknownType {
        /// The unrecognized `type` string.
        record_type: String,
    },
}

/// Normalizes one raw Claude Code JSONL record.
///
/// Envelope records (`assistant`/`user`/`attachment`/`system`) become a
/// [`NormalizedMessage`]; the nine sidecar types are classified into a
/// [`CodeSidecar`]. Deserialization tolerates unknown and absent fields.
///
/// # Errors
///
/// Returns [`NormalizeError`] if `line` is not valid JSON, if an envelope record
/// is missing a field required to build a message (`uuid`, `sessionId`,
/// `timestamp`), if the `timestamp` fails to parse, or if an identifier is
/// invalid.
pub fn normalize_code_record(line: &str, ctx: &CodeContext) -> Result<CodeOutcome, NormalizeError> {
    let record: RawRecord = serde_json::from_str(line)?;
    let outcome = match record.record_type {
        RecordType::Assistant | RecordType::User | RecordType::System | RecordType::Attachment => {
            CodeOutcome::Message(Box::new(envelope_to_message(&record, ctx)?))
        }
        RecordType::AiTitle | RecordType::CustomTitle => {
            let title = record.ai_title.or(record.custom_title).unwrap_or_default();
            CodeOutcome::Sidecar(CodeSidecar::Title(title))
        }
        RecordType::LastPrompt => CodeOutcome::Sidecar(CodeSidecar::LastPrompt(
            record.last_prompt.unwrap_or_default(),
        )),
        RecordType::AgentName => CodeOutcome::Sidecar(CodeSidecar::AgentName(
            record.agent_name.unwrap_or_default(),
        )),
        RecordType::PrLink => {
            CodeOutcome::Sidecar(CodeSidecar::PrLink(record.pr_url.unwrap_or_default()))
        }
        RecordType::PermissionMode => transient("permission-mode"),
        RecordType::Mode => transient("mode"),
        RecordType::QueueOperation => transient("queue-operation"),
        RecordType::FileHistorySnapshot => transient("file-history-snapshot"),
        RecordType::Unknown => CodeOutcome::Sidecar(CodeSidecar::UnknownType {
            record_type: raw_type(line),
        }),
    };
    Ok(outcome)
}

fn transient(record_type: &'static str) -> CodeOutcome {
    CodeOutcome::Sidecar(CodeSidecar::TransientState { record_type })
}

fn envelope_to_message(
    record: &RawRecord,
    ctx: &CodeContext,
) -> Result<NormalizedMessage, NormalizeError> {
    let uuid = record
        .uuid
        .as_deref()
        .ok_or(NormalizeError::MissingField { field: "uuid" })?;
    let id = MessageId::new(uuid)?;

    let session = record
        .session_id
        .as_deref()
        .ok_or(NormalizeError::MissingField { field: "sessionId" })?;
    let mut provenance = Provenance::new(SessionId::new(session)?);
    if let Some(cwd) = &record.cwd {
        provenance = provenance.with_project_cwd(PathBuf::from(cwd));
    }
    if let Some(model) = record.message.as_ref().and_then(|m| m.model.as_deref()) {
        provenance = provenance.with_model(ModelId::new(model)?);
    }
    if let Some(root) = &ctx.config_root {
        provenance = provenance.with_config_root(root.clone());
    }
    if let Some(machine) = &ctx.machine {
        provenance = provenance.with_machine(machine.clone());
    }

    let created: jiff::Timestamp = record
        .timestamp
        .as_deref()
        .ok_or(NormalizeError::MissingField { field: "timestamp" })?
        .parse()?;

    let locator = Locator::new(format!("{}#{uuid}", ctx.source_file))?;
    let raw_ref = RawRef::new(Source::Code, locator);

    let message = NormalizedMessage::new(
        id,
        provenance,
        role_of(record),
        blocks_of(record),
        thread_of(record, ctx)?,
        created,
        raw_ref,
    );
    Ok(message.with_kind(kind_of(record.record_type)))
}

/// Classifies an envelope record for retrieval (arc-plan v1.5): `user`/
/// `assistant` are authored turns, `attachment` is injected context, and
/// `system` is a telemetry/structural event.
fn kind_of(record_type: RecordType) -> MessageKind {
    match record_type {
        RecordType::Attachment => MessageKind::Context,
        RecordType::System => MessageKind::Event,
        // user / assistant (the only other types that reach here) are authored.
        _ => MessageKind::Authored,
    }
}

/// Maps the record's `message.role` (preferred) or its `type` onto a [`Role`].
fn role_of(record: &RawRecord) -> Role {
    match record.message.as_ref().and_then(|m| m.role.as_deref()) {
        Some("user" | "human") => Role::Human,
        Some("assistant") => Role::Assistant,
        Some("system") => Role::System,
        Some("tool") => Role::Tool,
        _ => match record.record_type {
            RecordType::User => Role::Human,
            RecordType::Assistant => Role::Assistant,
            // `attachment` and `system` carry no conversational role — they are
            // harness/system context; anything else here is unreachable.
            _ => Role::System,
        },
    }
}

/// Threading, re-homing across compaction boundaries.
///
/// A `compact_boundary` is now an [`Event`](MessageKind::Event), not an authored
/// message, but in the real data a post-compaction authored message's
/// `parentUuid` points *at* the boundary (which itself carries
/// `logicalParentUuid` → the pre-compaction tail). So when a record's effective
/// parent is a known boundary, thread it to the boundary's bridge target
/// instead — the authored message chains across the (skipped) Event boundary to
/// the pre-compaction tail. Own-`logicalParentUuid` also acts as a parent, so
/// the boundary record itself threads to that tail.
fn thread_of(record: &RawRecord, ctx: &CodeContext) -> Result<Thread, NormalizeError> {
    match record
        .parent_uuid
        .as_deref()
        .or(record.logical_parent_uuid.as_deref())
    {
        Some(parent) => {
            let effective = ctx
                .compaction_bridges
                .get(parent)
                .map_or(parent, String::as_str);
            Ok(Thread::child(MessageId::new(effective)?))
        }
        None => Ok(Thread::root()),
    }
}

/// Scans a session's raw records for compaction bridges, returning a map from
/// each bridging record's `uuid` to the `logicalParentUuid` it bridges to (the
/// pre-compaction tail). Feed the result into [`CodeContext::compaction_bridges`]
/// so the normalizer can thread post-compaction messages across the boundary.
///
/// This is the session-level pre-pass that per-record normalization requires: a
/// post-compaction message only names the boundary, not the tail the boundary
/// bridges to. Lines that do not parse are skipped (open-union posture). Only
/// `compact_boundary` records carry `logicalParentUuid`, so gating on its
/// presence identifies exactly the bridges.
#[must_use]
pub fn collect_compaction_bridges<'a>(
    lines: impl IntoIterator<Item = &'a str>,
) -> HashMap<String, String> {
    let mut bridges = HashMap::new();
    for line in lines {
        let Ok(record) = serde_json::from_str::<RawRecord>(line) else {
            continue;
        };
        if let (Some(uuid), Some(logical)) = (record.uuid, record.logical_parent_uuid) {
            bridges.insert(uuid, logical);
        }
    }
    bridges
}

/// Derives the content blocks: `message.content` if present, else an
/// `attachment` payload, else a top-level `content`, else none.
fn blocks_of(record: &RawRecord) -> Vec<Block> {
    if let Some(content) = record.message.as_ref().and_then(|m| m.content.as_ref()) {
        return blocks_from_content(content);
    }
    if let Some(attachment) = &record.attachment {
        return vec![Block::Meta {
            kind: "attachment".to_string(),
            data: attachment.to_string(),
        }];
    }
    if let Some(content) = &record.content {
        return blocks_from_content(content);
    }
    Vec::new()
}

fn blocks_from_content(value: &serde_json::Value) -> Vec<Block> {
    match value {
        serde_json::Value::String(text) => vec![Block::Text { text: text.clone() }],
        serde_json::Value::Array(items) => items.iter().map(block_from_value).collect(),
        other => vec![Block::Meta {
            kind: "content".to_string(),
            data: other.to_string(),
        }],
    }
}

fn block_from_value(value: &serde_json::Value) -> Block {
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

/// Re-reads just the `type` field to report an unrecognized record type.
fn raw_type(line: &str) -> String {
    #[derive(Deserialize)]
    struct TypeProbe {
        #[serde(rename = "type")]
        record_type: String,
    }
    serde_json::from_str::<TypeProbe>(line)
        .map(|p| p.record_type)
        .unwrap_or_default()
}

/// The 13 Code record types (corpus-map §2a) plus an `Unknown` catch-all for
/// forward compatibility. Private, so the `match` in [`normalize_code_record`]
/// is exhaustive over exactly these.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum RecordType {
    Assistant,
    User,
    Attachment,
    System,
    AiTitle,
    LastPrompt,
    PermissionMode,
    Mode,
    FileHistorySnapshot,
    AgentName,
    QueueOperation,
    PrLink,
    CustomTitle,
    #[serde(other)]
    Unknown,
}

/// A raw Code JSONL record. Every field is optional (serde maps a missing
/// `Option` to `None`) and unknown fields are ignored — the open-union posture.
#[derive(Debug, Deserialize)]
struct RawRecord {
    #[serde(rename = "type")]
    record_type: RecordType,
    uuid: Option<String>,
    #[serde(rename = "parentUuid")]
    parent_uuid: Option<String>,
    #[serde(rename = "logicalParentUuid")]
    logical_parent_uuid: Option<String>,
    #[serde(rename = "sessionId")]
    session_id: Option<String>,
    cwd: Option<String>,
    timestamp: Option<String>,
    message: Option<RawMessage>,
    attachment: Option<serde_json::Value>,
    content: Option<serde_json::Value>,
    #[serde(rename = "aiTitle")]
    ai_title: Option<String>,
    #[serde(rename = "customTitle")]
    custom_title: Option<String>,
    #[serde(rename = "lastPrompt")]
    last_prompt: Option<String>,
    #[serde(rename = "agentName")]
    agent_name: Option<String>,
    #[serde(rename = "prUrl")]
    pr_url: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RawMessage {
    role: Option<String>,
    model: Option<String>,
    content: Option<serde_json::Value>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx() -> CodeContext {
        CodeContext {
            config_root: Some(PathBuf::from("/Users/x/.claude")),
            machine: Some(MachineId::new("laptop-1").unwrap()),
            source_file: "session.jsonl".to_string(),
            ..Default::default()
        }
    }

    fn message(outcome: CodeOutcome) -> NormalizedMessage {
        match outcome {
            CodeOutcome::Message(m) => *m,
            CodeOutcome::Sidecar(s) => panic!("expected a message, got sidecar {s:?}"),
        }
    }

    fn normalize(line: &str) -> CodeOutcome {
        normalize_code_record(line, &ctx()).unwrap()
    }

    #[test]
    fn code_deser_tolerates_unknown_and_absent_fields() {
        // Unknown top-level + message fields, and absent `cwd`/`model`, all fine.
        let line = r#"{"type":"user","uuid":"u1","parentUuid":null,"sessionId":"s1",
            "timestamp":"2026-06-18T03:12:12.356Z","futureTopLevel":123,
            "message":{"role":"user","content":"hi","brandNewField":true}}"#;
        assert!(matches!(normalize(line), CodeOutcome::Message(_)));
    }

    #[test]
    fn code_role_maps_type_and_role() {
        let cases = [
            (
                r#"{"type":"user","uuid":"u","sessionId":"s","timestamp":"2026-06-18T00:00:00Z","message":{"role":"user","content":"x"}}"#,
                Role::Human,
            ),
            (
                r#"{"type":"assistant","uuid":"a","sessionId":"s","timestamp":"2026-06-18T00:00:00Z","message":{"role":"assistant","content":[]}}"#,
                Role::Assistant,
            ),
            (
                r#"{"type":"system","uuid":"y","sessionId":"s","timestamp":"2026-06-18T00:00:00Z","subtype":"turn_duration"}"#,
                Role::System,
            ),
            (
                r#"{"type":"attachment","uuid":"t","sessionId":"s","timestamp":"2026-06-18T00:00:00Z","attachment":{"type":"file"}}"#,
                Role::System,
            ),
        ];
        for (line, want) in cases {
            assert_eq!(message(normalize(line)).role(), want, "line: {line}");
        }
    }

    #[test]
    fn code_blocks_maps_content_types() {
        let line = r#"{"type":"assistant","uuid":"a1","sessionId":"s1","timestamp":"2026-06-18T00:00:00Z",
            "message":{"role":"assistant","content":[
                {"type":"text","text":"hello"},
                {"type":"thinking","thinking":"hmm"},
                {"type":"tool_use","name":"Bash","input":{"cmd":"ls"}},
                {"type":"tool_result","content":"stdout here"},
                {"type":"token_budget","remaining":42}
            ]}}"#;
        let msg = message(normalize(line));
        let blocks = msg.blocks();
        assert_eq!(blocks.len(), 5);
        assert!(matches!(&blocks[0], Block::Text { text } if text == "hello"));
        assert!(matches!(&blocks[1], Block::Thinking { text } if text == "hmm"));
        assert!(matches!(&blocks[2], Block::ToolUse { name, .. } if name == "Bash"));
        assert!(matches!(&blocks[3], Block::ToolResult { output } if output == "stdout here"));
        assert!(matches!(&blocks[4], Block::Meta { kind, .. } if kind == "token_budget"));
    }

    #[test]
    fn code_blocks_string_content_is_single_text() {
        let line = r#"{"type":"user","uuid":"u1","sessionId":"s1","timestamp":"2026-06-18T00:00:00Z","message":{"role":"user","content":"just a string"}}"#;
        let msg = message(normalize(line));
        assert_eq!(msg.blocks().len(), 1);
        assert!(matches!(&msg.blocks()[0], Block::Text { text } if text == "just a string"));
    }

    #[test]
    fn code_provenance_maps_fields() {
        let line = r#"{"type":"assistant","uuid":"a1","sessionId":"s-42","cwd":"/home/x/proj","timestamp":"2026-06-18T00:00:00Z","message":{"role":"assistant","model":"claude-opus-4-8","content":[]}}"#;
        let prov = message(normalize(line)).provenance().clone();
        assert_eq!(prov.session_or_conversation().as_str(), "s-42");
        assert_eq!(prov.project_cwd(), Some(&PathBuf::from("/home/x/proj")));
        assert_eq!(prov.model().map(ModelId::as_str), Some("claude-opus-4-8"));
        assert_eq!(prov.config_root(), Some(&PathBuf::from("/Users/x/.claude")));
        assert!(prov.machine().is_some());
        assert!(prov.account().is_none(), "Code has no account");
    }

    #[test]
    fn code_thread_root_child_and_compaction_bridge() {
        let root = r#"{"type":"user","uuid":"u1","parentUuid":null,"sessionId":"s","timestamp":"2026-06-18T00:00:00Z","message":{"role":"user","content":"x"}}"#;
        assert!(message(normalize(root)).thread().is_root());

        let child = r#"{"type":"assistant","uuid":"a1","parentUuid":"u1","sessionId":"s","timestamp":"2026-06-18T00:00:00Z","message":{"role":"assistant","content":[]}}"#;
        let t = message(normalize(child));
        assert!(!t.thread().is_root());
        assert_eq!(t.thread().parent_id().map(MessageId::as_str), Some("u1"));

        // parentUuid null but logicalParentUuid present → bridged child, not root.
        let bridged = r#"{"type":"system","uuid":"b1","parentUuid":null,"logicalParentUuid":"pre-compact","sessionId":"s","timestamp":"2026-06-18T00:00:00Z","subtype":"compact_boundary"}"#;
        let b = message(normalize(bridged));
        assert!(
            !b.thread().is_root(),
            "compaction bridge should not be a root"
        );
        assert_eq!(
            b.thread().parent_id().map(MessageId::as_str),
            Some("pre-compact")
        );
    }

    #[test]
    fn code_timestamp_parses_and_errors() {
        let good = r#"{"type":"user","uuid":"u1","sessionId":"s","timestamp":"2026-06-18T03:12:12.356Z","message":{"role":"user","content":"x"}}"#;
        let msg = message(normalize(good));
        assert_eq!(msg.created(), msg.updated());
        assert_eq!(msg.created(), "2026-06-18T03:12:12.356Z".parse().unwrap());

        let bad = r#"{"type":"user","uuid":"u1","sessionId":"s","timestamp":"not-a-timestamp","message":{"role":"user","content":"x"}}"#;
        assert!(matches!(
            normalize_code_record(bad, &ctx()),
            Err(NormalizeError::Timestamp(_))
        ));

        let missing = r#"{"type":"user","uuid":"u1","sessionId":"s","message":{"role":"user","content":"x"}}"#;
        assert!(matches!(
            normalize_code_record(missing, &ctx()),
            Err(NormalizeError::MissingField { field: "timestamp" })
        ));
    }

    #[test]
    fn code_disposition_all_13_types() {
        let ts = r#""timestamp":"2026-06-18T00:00:00Z""#;
        // 4 envelope types → Message, each with its retrieval kind (M-6 split).
        let envelope_kinds = [
            ("assistant", MessageKind::Authored),
            ("user", MessageKind::Authored),
            ("attachment", MessageKind::Context),
            ("system", MessageKind::Event),
        ];
        for (ty, want_kind) in envelope_kinds {
            let line = format!(r#"{{"type":"{ty}","uuid":"x","sessionId":"s",{ts}}}"#);
            assert_eq!(message(normalize(&line)).kind(), want_kind, "{ty} kind");
        }
        // 9 sidecars → the right CodeSidecar.
        let sidecar = |line: &str| match normalize(line) {
            CodeOutcome::Sidecar(s) => s,
            CodeOutcome::Message(_) => panic!("expected sidecar"),
        };
        assert!(matches!(
            sidecar(r#"{"type":"ai-title","aiTitle":"T","sessionId":"s"}"#),
            CodeSidecar::Title(t) if t == "T"
        ));
        assert!(matches!(
            sidecar(r#"{"type":"custom-title","customTitle":"C","sessionId":"s"}"#),
            CodeSidecar::Title(t) if t == "C"
        ));
        assert!(matches!(
            sidecar(r#"{"type":"last-prompt","lastPrompt":"P","sessionId":"s"}"#),
            CodeSidecar::LastPrompt(_)
        ));
        assert!(matches!(
            sidecar(r#"{"type":"agent-name","agentName":"A","sessionId":"s"}"#),
            CodeSidecar::AgentName(_)
        ));
        assert!(matches!(
            sidecar(r#"{"type":"pr-link","prUrl":"http://x","sessionId":"s"}"#),
            CodeSidecar::PrLink(_)
        ));
        for ty in [
            "permission-mode",
            "mode",
            "queue-operation",
            "file-history-snapshot",
        ] {
            let line = format!(r#"{{"type":"{ty}","sessionId":"s"}}"#);
            assert!(
                matches!(sidecar(&line), CodeSidecar::TransientState { record_type } if record_type == ty),
                "{ty} should be transient state"
            );
        }
        // Unknown type → UnknownType, carrying the string.
        assert!(matches!(
            sidecar(r#"{"type":"brand-new-2027","sessionId":"s"}"#),
            CodeSidecar::UnknownType { record_type } if record_type == "brand-new-2027"
        ));
    }

    #[test]
    fn code_raw_ref_on_every_message() {
        let line = r#"{"type":"user","uuid":"u-99","sessionId":"s","timestamp":"2026-06-18T00:00:00Z","message":{"role":"user","content":"x"}}"#;
        let msg = message(normalize(line));
        assert_eq!(msg.raw_ref().source(), Source::Code);
        assert_eq!(msg.raw_ref().locator().as_str(), "session.jsonl#u-99");
    }

    #[test]
    fn code_kind_authored() {
        for ty in ["user", "assistant"] {
            let line = format!(
                r#"{{"type":"{ty}","uuid":"x","sessionId":"s","timestamp":"2026-06-18T00:00:00Z","message":{{"role":"{ty}","content":[]}}}}"#
            );
            assert_eq!(
                message(normalize(&line)).kind(),
                MessageKind::Authored,
                "{ty}"
            );
        }
    }

    #[test]
    fn code_kind_context() {
        let line = r#"{"type":"attachment","uuid":"t","sessionId":"s","timestamp":"2026-06-18T00:00:00Z","attachment":{"type":"file","content":"x"}}"#;
        let msg = message(normalize(line));
        assert_eq!(msg.kind(), MessageKind::Context);
        // attachment content is kept as a Meta block (not dropped).
        assert!(matches!(&msg.blocks()[0], Block::Meta { kind, .. } if kind == "attachment"));
    }

    #[test]
    fn code_kind_event() {
        let line = r#"{"type":"system","uuid":"y","sessionId":"s","timestamp":"2026-06-18T00:00:00Z","subtype":"turn_duration"}"#;
        assert_eq!(message(normalize(line)).kind(), MessageKind::Event);
    }

    #[test]
    fn code_compaction_rehome() {
        // Real shape (verified in-trust-domain): the boundary has parentUuid null
        // + logicalParentUuid → pre-tail; the post-compaction message's parentUuid
        // points AT the boundary.
        let boundary = r#"{"type":"system","uuid":"bnd","parentUuid":null,"logicalParentUuid":"pre-tail","sessionId":"s","timestamp":"2026-06-18T00:00:00Z","subtype":"compact_boundary"}"#;
        let post = r#"{"type":"user","uuid":"post","parentUuid":"bnd","sessionId":"s","timestamp":"2026-06-18T00:00:01Z","message":{"role":"user","content":"resumed"}}"#;

        let bridges = collect_compaction_bridges([boundary, post]);
        assert_eq!(bridges.get("bnd").map(String::as_str), Some("pre-tail"));

        let ctx = CodeContext {
            source_file: "session.jsonl".to_string(),
            compaction_bridges: bridges,
            ..Default::default()
        };

        // The authored post-compaction message threads ACROSS the (Event) boundary
        // to the pre-compaction tail — not to the boundary itself.
        let post_msg = match normalize_code_record(post, &ctx).unwrap() {
            CodeOutcome::Message(m) => *m,
            CodeOutcome::Sidecar(_) => panic!("expected message"),
        };
        assert_eq!(post_msg.kind(), MessageKind::Authored);
        assert_eq!(
            post_msg.thread().parent_id().map(MessageId::as_str),
            Some("pre-tail"),
            "post-compaction message must re-home to the pre-compaction tail"
        );

        // The boundary itself is an Event that threads to the pre-compaction tail.
        let boundary_msg = match normalize_code_record(boundary, &ctx).unwrap() {
            CodeOutcome::Message(m) => *m,
            CodeOutcome::Sidecar(_) => panic!("expected message"),
        };
        assert_eq!(boundary_msg.kind(), MessageKind::Event);
        assert_eq!(
            boundary_msg.thread().parent_id().map(MessageId::as_str),
            Some("pre-tail")
        );
    }
}
