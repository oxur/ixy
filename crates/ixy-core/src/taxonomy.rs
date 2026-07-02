//! The closed taxonomies a message is classified by: its [`Source`] and [`Role`].
//!
//! Both are `#[non_exhaustive]` (guideline TD-07): the corpus spans multiple
//! Claude surfaces and the discovery arc may yet surface a role or source the
//! current model does not name, so downstream `match`es must carry a wildcard.

/// Which store a normalized message was recovered from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Source {
    /// Claude Code per-session JSONL (`~/.claude*/projects/**/*.jsonl`).
    Code,
    /// Claude Desktop account export (`conversations.json`).
    Desktop,
}

/// The role of a message's author, unified across sources.
///
/// Code's record `type` and Desktop's `sender` both map onto this enum; tool
/// invocations and their results are *content blocks* (see [`Block`]), not roles.
///
/// [`Block`]: crate::Block
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Role {
    /// A human turn (Code `user` prompt, Desktop `human`).
    Human,
    /// An assistant turn.
    Assistant,
    /// A system message.
    System,
    /// A tool-role turn (tool output surfaced as its own message).
    Tool,
}

/// How a normalized message should be treated by retrieval (arc-plan v1.5).
///
/// The corpus message stream mixes authored conversation with injected context
/// and telemetry/structural events. This marker lets arc03 embed the right
/// subset **without dropping anything** — every message is retained and pointed
/// at by a [`RawRef`](crate::RawRef); the kind only decides what gets embedded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum MessageKind {
    /// An authored conversational turn (human or assistant) — the embeddable
    /// message stream. The default for a new [`NormalizedMessage`].
    ///
    /// [`NormalizedMessage`]: crate::NormalizedMessage
    Authored,
    /// Injected context: real content that is not an authored turn (e.g. a Code
    /// `attachment`). Kept and retrievable; arc03 chooses whether to embed it.
    Context,
    /// A telemetry or structural event (e.g. a Code `system` record —
    /// `turn_duration`, `compact_boundary`). Kept for queryability, never embedded.
    Event,
}
