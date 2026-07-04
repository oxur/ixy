//! Non-message corpus entities: the surrounding context that is *not* a
//! [`NormalizedMessage`](crate::NormalizedMessage) but is still first-class,
//! queryable, and non-lossy.
//!
//! Per the arc02·slice06 disposition table (operator-confirmed):
//!
//! - [`Project`] — a Desktop `projects/*.json`: a custom-instruction template
//!   plus attached reference docs.
//! - [`Memory`] — the Desktop `memories.json`: distilled per-account memory.
//! - [`SessionMeta`] — Code session labels folded from the *kept*
//!   [`CodeSidecar`](crate::CodeSidecar)s (titles, PR links, agent names).
//!
//! Every kept entity carries a [`RawRef`] (non-lossy), exactly like a message.
//! Excluded elements (`last-prompt`, the transient-state sidecars,
//! `history.jsonl`, `sessions/*.json`) are *not* modeled here — they remain in
//! the raw bedrock (exclude ≠ delete).
//!
//! # Redaction
//!
//! Project prompt-templates, doc contents, and the memory blobs are
//! user-authored content that can hold secrets or PII (the real
//! `conversations_memory` contains personal context). Their [`Debug`]
//! implementations therefore redact those bodies — printing lengths and labels,
//! never the content — consistent with [`Block`](crate::Block) and
//! [`NormalizedMessage`](crate::NormalizedMessage) (guideline API-18).

use std::collections::BTreeMap;
use std::fmt;

use serde::Deserialize;

use crate::code::CodeSidecar;
use crate::error::NormalizeError;
use crate::ids::{AccountId, DocId, Locator, ProjectId, SessionId};
use crate::raw_ref::RawRef;
use crate::taxonomy::Source;

/// A document attached to a [`Project`] (`projects/*.json` `docs[]`).
#[derive(Clone, PartialEq, Eq)]
pub struct ProjectDoc {
    id: DocId,
    filename: String,
    content: String,
    created_at: String,
}

impl ProjectDoc {
    /// The document identifier.
    #[must_use]
    pub fn id(&self) -> &DocId {
        &self.id
    }
    /// The document filename.
    #[must_use]
    pub fn filename(&self) -> &str {
        &self.filename
    }
    /// The document body (may contain secrets — redacted in `Debug`).
    #[must_use]
    pub fn content(&self) -> &str {
        &self.content
    }
    /// The source-format creation timestamp string.
    #[must_use]
    pub fn created_at(&self) -> &str {
        &self.created_at
    }
}

impl fmt::Debug for ProjectDoc {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ProjectDoc")
            .field("id", &self.id)
            .field("filename", &self.filename)
            .field("created_at", &self.created_at)
            .field("content_len", &self.content.len())
            .finish()
    }
}

/// A Desktop Project: a custom-instruction `prompt_template` plus attached docs.
///
/// High-signal context — the project intent and its reference material. The
/// `prompt_template` and doc contents are redacted in [`Debug`] (see module
/// docs) but fully available via the accessors for downstream embedding.
#[derive(Clone, PartialEq, Eq)]
pub struct Project {
    id: ProjectId,
    name: String,
    description: String,
    prompt_template: String,
    docs: Vec<ProjectDoc>,
    raw_ref: RawRef,
}

impl Project {
    /// The project identifier.
    #[must_use]
    pub fn id(&self) -> &ProjectId {
        &self.id
    }
    /// The project name (a label).
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }
    /// The project description (a label).
    #[must_use]
    pub fn description(&self) -> &str {
        &self.description
    }
    /// The custom-instruction template (redacted in `Debug`).
    #[must_use]
    pub fn prompt_template(&self) -> &str {
        &self.prompt_template
    }
    /// The attached documents.
    #[must_use]
    pub fn docs(&self) -> &[ProjectDoc] {
        &self.docs
    }
    /// The non-lossy pointer to the bedrock `projects/*.json`.
    #[must_use]
    pub fn raw_ref(&self) -> &RawRef {
        &self.raw_ref
    }
}

impl fmt::Debug for Project {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Project")
            .field("id", &self.id)
            .field("name", &self.name)
            .field("description", &self.description)
            .field("prompt_template_len", &self.prompt_template.len())
            .field("docs", &self.docs)
            .field("raw_ref", &self.raw_ref)
            .finish()
    }
}

/// The distilled per-account memory (`memories.json`).
///
/// `conversations_memory` and `project_memories` are personal content and are
/// redacted in [`Debug`]; the accessors expose them for downstream use.
// The field names mirror the source `memories.json` schema verbatim so the
// mapping is obvious; that fidelity is worth more than avoiding the
// name-repeats-type lint.
#[allow(clippy::struct_field_names)]
#[derive(Clone, PartialEq, Eq)]
pub struct Memory {
    account: AccountId,
    conversations_memory: String,
    project_memories: serde_json::Value,
    raw_ref: RawRef,
}

impl Memory {
    /// The account this memory belongs to.
    #[must_use]
    pub fn account(&self) -> &AccountId {
        &self.account
    }
    /// The free-text conversations memory (redacted in `Debug`).
    #[must_use]
    pub fn conversations_memory(&self) -> &str {
        &self.conversations_memory
    }
    /// The structured per-project memory (redacted in `Debug`).
    #[must_use]
    pub fn project_memories(&self) -> &serde_json::Value {
        &self.project_memories
    }
    /// The non-lossy pointer to the bedrock `memories.json`.
    #[must_use]
    pub fn raw_ref(&self) -> &RawRef {
        &self.raw_ref
    }
}

impl fmt::Debug for Memory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Memory")
            .field("account", &self.account)
            .field("conversations_memory_len", &self.conversations_memory.len())
            .field("project_memories", &"<redacted>")
            .field("raw_ref", &self.raw_ref)
            .finish()
    }
}

/// Code session metadata folded from the kept sidecars, keyed by session.
///
/// Titles, PR links, and agent names are labels/provenance (not secret), so this
/// type derives [`Debug`] normally.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionMeta {
    session_id: SessionId,
    title: Option<String>,
    pr_links: Vec<String>,
    agent_names: Vec<String>,
    raw_ref: RawRef,
}

impl SessionMeta {
    /// The session this metadata describes.
    #[must_use]
    pub fn session_id(&self) -> &SessionId {
        &self.session_id
    }
    /// The session title, if any (`ai-title` / `custom-title`).
    #[must_use]
    pub fn title(&self) -> Option<&str> {
        self.title.as_deref()
    }
    /// Any PR links associated with the session.
    #[must_use]
    pub fn pr_links(&self) -> &[String] {
        &self.pr_links
    }
    /// Any sub-agent names seen in the session.
    #[must_use]
    pub fn agent_names(&self) -> &[String] {
        &self.agent_names
    }
    /// The non-lossy pointer to the bedrock session.
    #[must_use]
    pub fn raw_ref(&self) -> &RawRef {
        &self.raw_ref
    }
}

/// Extracts a [`Project`] from a Desktop `projects/*.json` document.
///
/// # Errors
///
/// Returns [`NormalizeError`] if `json` is invalid, if the project or a doc is
/// missing its `uuid`, or if an identifier is invalid.
pub fn extract_project(json: &str) -> Result<Project, NormalizeError> {
    let raw: RawProject = serde_json::from_str(json)?;
    let uuid = raw
        .uuid
        .as_deref()
        .ok_or(NormalizeError::MissingField { field: "uuid" })?;
    let docs = raw
        .docs
        .unwrap_or_default()
        .into_iter()
        .map(project_doc)
        .collect::<Result<Vec<_>, _>>()?;
    let raw_ref = RawRef::new(
        Source::Desktop,
        Locator::new(format!("projects/{uuid}.json"))?,
    );
    Ok(Project {
        id: ProjectId::new(uuid)?,
        name: raw.name.unwrap_or_default(),
        description: raw.description.unwrap_or_default(),
        prompt_template: raw.prompt_template.unwrap_or_default(),
        docs,
        raw_ref,
    })
}

fn project_doc(raw: RawProjectDoc) -> Result<ProjectDoc, NormalizeError> {
    let uuid = raw.uuid.as_deref().ok_or(NormalizeError::MissingField {
        field: "docs[].uuid",
    })?;
    Ok(ProjectDoc {
        id: DocId::new(uuid)?,
        filename: raw.filename.unwrap_or_default(),
        content: raw.content.unwrap_or_default(),
        created_at: raw.created_at.unwrap_or_default(),
    })
}

/// Extracts the account [`Memory`] entries from a Desktop `memories.json`.
///
/// `memories.json` is an array (one element per account, in practice one); this
/// returns one [`Memory`] per element.
///
/// # Errors
///
/// Returns [`NormalizeError`] if `json` is invalid, if an entry is missing its
/// `account_uuid`, or if the account id is invalid.
pub fn extract_memory(json: &str) -> Result<Vec<Memory>, NormalizeError> {
    let raws: Vec<RawMemory> = serde_json::from_str(json)?;
    raws.into_iter().map(memory).collect()
}

fn memory(raw: RawMemory) -> Result<Memory, NormalizeError> {
    let account = raw
        .account_uuid
        .as_deref()
        .ok_or(NormalizeError::MissingField {
            field: "account_uuid",
        })?;
    let raw_ref = RawRef::new(
        Source::Desktop,
        Locator::new(format!("memories.json#{account}"))?,
    );
    Ok(Memory {
        account: AccountId::new(account)?,
        conversations_memory: raw.conversations_memory.unwrap_or_default(),
        project_memories: raw.project_memories.unwrap_or(serde_json::Value::Null),
        raw_ref,
    })
}

/// Folds the kept Code sidecars into per-session [`SessionMeta`], keyed by the
/// `sessionId` paired with each sidecar.
///
/// `Title` → the session title (last seen wins), `PrLink` → appended, `AgentName`
/// → appended. `LastPrompt`, the transient-state sidecars, and unknown types are
/// excluded (they carry no session-label value). Output is sorted by session id
/// for determinism.
///
/// # Errors
///
/// Returns [`NormalizeError`] only if a session-id-derived locator is invalid
/// (does not occur for validated ids).
pub fn extract_session_meta<I>(sidecars: I) -> Result<Vec<SessionMeta>, NormalizeError>
where
    I: IntoIterator<Item = (SessionId, CodeSidecar)>,
{
    let mut by_session: BTreeMap<SessionId, SessionMetaParts> = BTreeMap::new();
    for (session_id, sidecar) in sidecars {
        let parts = by_session.entry(session_id).or_default();
        match sidecar {
            CodeSidecar::Title(title) => parts.title = Some(title),
            CodeSidecar::PrLink(url) => parts.pr_links.push(url),
            CodeSidecar::AgentName(name) => parts.agent_names.push(name),
            // last-prompt / transient-state / unknown are excluded from SessionMeta.
            _ => {}
        }
    }
    by_session
        .into_iter()
        .map(|(session_id, parts)| {
            let raw_ref = RawRef::new(Source::Code, Locator::new(format!("session:{session_id}"))?);
            Ok(SessionMeta {
                session_id,
                title: parts.title,
                pr_links: parts.pr_links,
                agent_names: parts.agent_names,
                raw_ref,
            })
        })
        .collect()
}

#[derive(Default)]
struct SessionMetaParts {
    title: Option<String>,
    pr_links: Vec<String>,
    agent_names: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct RawProject {
    uuid: Option<String>,
    name: Option<String>,
    description: Option<String>,
    prompt_template: Option<String>,
    docs: Option<Vec<RawProjectDoc>>,
}

#[derive(Debug, Deserialize)]
struct RawProjectDoc {
    uuid: Option<String>,
    filename: Option<String>,
    content: Option<String>,
    created_at: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RawMemory {
    account_uuid: Option<String>,
    conversations_memory: Option<String>,
    project_memories: Option<serde_json::Value>,
}

#[cfg(test)]
mod tests {
    use super::*;

    const PROJECT: &str = r#"{
        "uuid":"proj-1","name":"ixy","description":"the tool",
        "prompt_template":"SECRET-INSTRUCTIONS","is_private":true,"futureField":9,
        "docs":[{"uuid":"doc-1","filename":"notes.md","content":"SECRET-DOC-BODY","created_at":"2026-06-01T00:00:00Z"}]
    }"#;

    #[test]
    fn pm_project_extract() {
        let project = extract_project(PROJECT).unwrap();
        assert_eq!(project.id().as_str(), "proj-1");
        assert_eq!(project.name(), "ixy");
        assert_eq!(project.prompt_template(), "SECRET-INSTRUCTIONS");
        assert_eq!(project.docs().len(), 1);
        assert_eq!(project.docs()[0].filename(), "notes.md");
        assert_eq!(project.docs()[0].content(), "SECRET-DOC-BODY");
    }

    #[test]
    fn pm_memory_extract() {
        let json = r#"[{"account_uuid":"acct-1","conversations_memory":"SECRET-MEMORY","project_memories":{"proj-1":"note"},"futureField":true}]"#;
        let memories = extract_memory(json).unwrap();
        assert_eq!(memories.len(), 1);
        assert_eq!(memories[0].account().as_str(), "acct-1");
        assert_eq!(memories[0].conversations_memory(), "SECRET-MEMORY");
        assert!(memories[0].project_memories().is_object());
    }

    #[test]
    fn pm_session_meta_fold() {
        let sid = |s: &str| SessionId::new(s).unwrap();
        let sidecars = vec![
            (sid("s1"), CodeSidecar::Title("First title".into())),
            (sid("s1"), CodeSidecar::Title("Custom title".into())), // last wins
            (sid("s1"), CodeSidecar::PrLink("http://pr/1".into())),
            (sid("s1"), CodeSidecar::AgentName("agent-a".into())),
            (sid("s2"), CodeSidecar::AgentName("agent-b".into())),
            // excluded sidecars are ignored:
            (sid("s1"), CodeSidecar::LastPrompt("resume".into())),
            (
                sid("s1"),
                CodeSidecar::TransientState {
                    record_type: "mode",
                },
            ),
        ];
        let metas = extract_session_meta(sidecars).unwrap();
        assert_eq!(metas.len(), 2, "one per session, sorted");
        let s1 = &metas[0];
        assert_eq!(s1.session_id().as_str(), "s1");
        assert_eq!(s1.title(), Some("Custom title"));
        assert_eq!(s1.pr_links(), ["http://pr/1"]);
        assert_eq!(s1.agent_names(), ["agent-a"]);
        assert_eq!(metas[1].session_id().as_str(), "s2");
    }

    #[test]
    fn pm_raw_ref_on_entities() {
        let project = extract_project(PROJECT).unwrap();
        assert_eq!(project.raw_ref().source(), Source::Desktop);
        assert_eq!(project.raw_ref().locator().as_str(), "projects/proj-1.json");

        let memories = extract_memory(
            r#"[{"account_uuid":"acct-9","conversations_memory":"m","project_memories":{}}]"#,
        )
        .unwrap();
        assert_eq!(memories[0].raw_ref().source(), Source::Desktop);
        assert_eq!(
            memories[0].raw_ref().locator().as_str(),
            "memories.json#acct-9"
        );

        let metas = extract_session_meta(vec![(
            SessionId::new("s9").unwrap(),
            CodeSidecar::Title("t".into()),
        )])
        .unwrap();
        assert_eq!(metas[0].raw_ref().source(), Source::Code);
        assert_eq!(metas[0].raw_ref().locator().as_str(), "session:s9");
    }

    #[test]
    fn pm_deser_tolerant() {
        // Unknown fields ignored; absent optional fields tolerated.
        let project =
            extract_project(r#"{"uuid":"p","brandNew":123,"docs":[{"uuid":"d","surprise":true}]}"#)
                .unwrap();
        assert_eq!(project.name(), ""); // absent → default
        assert_eq!(project.docs()[0].filename(), "");
        // Missing required uuid → error.
        assert!(matches!(
            extract_project(r#"{"name":"no-uuid"}"#),
            Err(NormalizeError::MissingField { field: "uuid" })
        ));
    }

    #[test]
    fn pm_debug_redacts() {
        let project = extract_project(PROJECT).unwrap();
        let rendered = format!("{project:?}");
        assert!(
            !rendered.contains("SECRET-INSTRUCTIONS"),
            "prompt leaked: {rendered}"
        );
        assert!(
            !rendered.contains("SECRET-DOC-BODY"),
            "doc body leaked: {rendered}"
        );
        assert!(rendered.contains("ixy"), "label should show");

        let memories =
            extract_memory(r#"[{"account_uuid":"a","conversations_memory":"SECRET-MEMORY","project_memories":{"k":"SECRET-PROJ-MEM"}}]"#)
                .unwrap();
        let rendered = format!("{:?}", memories[0]);
        assert!(
            !rendered.contains("SECRET-MEMORY"),
            "memory leaked: {rendered}"
        );
        assert!(
            !rendered.contains("SECRET-PROJ-MEM"),
            "project memory leaked: {rendered}"
        );
    }
}
