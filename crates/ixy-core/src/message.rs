//! The flagship type: a single message normalized from either source.

use std::fmt;

use jiff::Timestamp;

use crate::block::Block;
use crate::corpus::MessageKey;
use crate::ids::MessageId;
use crate::provenance::Provenance;
use crate::raw_ref::RawRef;
use crate::taxonomy::{MessageKind, Role, Source};
use crate::thread::Thread;

/// A single message, normalized from Claude Code or Claude Desktop into one
/// uniform shape that everything downstream builds on.
///
/// The type both source normalizers (arc02 slice02/03) target. Its
/// [`source`](Self::source) is derived from its [`raw_ref`](Self::raw_ref) rather
/// than stored twice, so the source is single-sourced and cannot disagree with
/// the bedrock pointer.
///
/// # Redaction
///
/// Message content lives in [`Block`]s, whose [`Debug`] redacts bodies; this
/// type's [`Debug`] therefore never prints secret content either (guideline
/// API-18). See [`Block`] for the redaction contract.
///
/// # Examples
///
/// ```
/// use ixy_core::{
///     Block, MessageId, MessageKind, NormalizedMessage, Provenance, RawRef,
///     Role, SessionId, Source, Thread, Locator, ModelId,
/// };
///
/// // The message time is a parsed `jiff::Timestamp`, inferred here from `new`.
/// let msg = NormalizedMessage::new(
///     MessageId::new("m-1")?,
///     Provenance::new(SessionId::new("sess-1")?)
///         .with_model(ModelId::new("claude-opus-4-8")?),
///     Role::Assistant,
///     vec![Block::Text { text: "hello".into() }],
///     Thread::root(),
///     "2026-06-30T00:00:00Z".parse()?,
///     RawRef::new(Source::Code, Locator::new("session.jsonl#L1")?),
/// );
///
/// assert_eq!(msg.source(), Source::Code); // derived from raw_ref
/// assert_eq!(msg.kind(), MessageKind::Authored); // `new` defaults to Authored
/// assert_eq!(msg.created(), msg.updated()); // Code: `new` sets updated = created
/// assert!(msg.thread().is_root());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, PartialEq, Eq)]
pub struct NormalizedMessage {
    id: MessageId,
    provenance: Provenance,
    role: Role,
    kind: MessageKind,
    blocks: Vec<Block>,
    thread: Thread,
    created: Timestamp,
    updated: Timestamp,
    raw_ref: RawRef,
}

impl NormalizedMessage {
    /// Assembles a normalized message from its parts, taking `created` as the
    /// message time and setting `updated == created`.
    ///
    /// `raw_ref` is mandatory — this is the primary constructor, and it takes a
    /// [`RawRef`] by value, so a message can never exist without a pointer back
    /// to its bedrock record (the non-lossy invariant). The message's
    /// [`Source`] is taken from `raw_ref`.
    ///
    /// For a source that distinguishes edit time (Desktop `updated_at`), chain
    /// [`with_updated`](Self::with_updated). Code messages are unedited, so
    /// `updated == created` is the correct default (arc-plan v1.3).
    #[must_use]
    pub fn new(
        id: MessageId,
        provenance: Provenance,
        role: Role,
        blocks: Vec<Block>,
        thread: Thread,
        created: Timestamp,
        raw_ref: RawRef,
    ) -> Self {
        Self {
            id,
            provenance,
            role,
            kind: MessageKind::Authored,
            blocks,
            thread,
            created,
            updated: created,
            raw_ref,
        }
    }

    /// Overrides the `updated` time (for a source that tracks edits separately,
    /// e.g. Desktop `updated_at`).
    #[must_use]
    pub fn with_updated(mut self, updated: Timestamp) -> Self {
        self.updated = updated;
        self
    }

    /// Sets the [`MessageKind`] (defaults to [`MessageKind::Authored`]). The
    /// normalizers mark injected context and telemetry/structural events so
    /// arc03 can embed the right subset.
    #[must_use]
    pub fn with_kind(mut self, kind: MessageKind) -> Self {
        self.kind = kind;
        self
    }

    /// The message's own identifier.
    #[must_use]
    pub fn id(&self) -> &MessageId {
        &self.id
    }

    /// The cross-source identity [`MessageKey`] for this message — `(source,
    /// id)`. Two messages with the same uuid but different sources have
    /// different keys, so merge never conflates them.
    #[must_use]
    pub fn key(&self) -> MessageKey {
        MessageKey::new(self.source(), self.id.clone())
    }

    /// Which store the message was normalized from (derived from the raw ref).
    #[must_use]
    pub fn source(&self) -> Source {
        self.raw_ref.source()
    }

    /// The message's provenance (sparse across sources).
    #[must_use]
    pub fn provenance(&self) -> &Provenance {
        &self.provenance
    }

    /// The author role.
    #[must_use]
    pub fn role(&self) -> Role {
        self.role
    }

    /// How retrieval should treat this message (authored / context / event).
    #[must_use]
    pub fn kind(&self) -> MessageKind {
        self.kind
    }

    /// The content blocks.
    #[must_use]
    pub fn blocks(&self) -> &[Block] {
        &self.blocks
    }

    /// The threading position.
    #[must_use]
    pub fn thread(&self) -> &Thread {
        &self.thread
    }

    /// When the message was created.
    #[must_use]
    pub fn created(&self) -> Timestamp {
        self.created
    }

    /// When the message was last updated (`== created` unless the source tracks
    /// edits; slice04 merges on this).
    #[must_use]
    pub fn updated(&self) -> Timestamp {
        self.updated
    }

    /// The mandatory pointer back to the bedrock record.
    #[must_use]
    pub fn raw_ref(&self) -> &RawRef {
        &self.raw_ref
    }
}

impl fmt::Debug for NormalizedMessage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Redaction: every field here is safe to show — the only secret-bearing
        // field is `blocks`, and `Block`'s own `Debug` redacts bodies.
        f.debug_struct("NormalizedMessage")
            .field("id", &self.id)
            .field("source", &self.source())
            .field("role", &self.role)
            .field("kind", &self.kind)
            .field("created", &self.created)
            .field("updated", &self.updated)
            .field("thread", &self.thread)
            .field("provenance", &self.provenance)
            .field("raw_ref", &self.raw_ref)
            .field("block_count", &self.blocks.len())
            .field("blocks", &self.blocks)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ids::{Locator, SessionId};

    fn ts(s: &str) -> Timestamp {
        s.parse().unwrap()
    }

    fn sample() -> NormalizedMessage {
        NormalizedMessage::new(
            MessageId::new("m-1").unwrap(),
            Provenance::new(SessionId::new("sess-1").unwrap()),
            Role::Human,
            vec![Block::Text {
                text: "SECRET-BODY-xyz".into(),
            }],
            Thread::root(),
            ts("2026-06-30T00:00:00Z"),
            RawRef::new(Source::Code, Locator::new("session.jsonl#L1").unwrap()),
        )
    }

    #[test]
    fn raw_ref_required() {
        // `new` is the primary constructor and demands a `RawRef` by value; a
        // message therefore always carries its bedrock pointer.
        let msg = sample();
        assert_eq!(msg.raw_ref().source(), Source::Code);
        assert_eq!(msg.raw_ref().locator().as_str(), "session.jsonl#L1");
        // Source is single-sourced from the raw ref.
        assert_eq!(msg.source(), msg.raw_ref().source());
    }

    #[test]
    fn new_sets_updated_to_created_and_with_updated_overrides() {
        let msg = sample();
        assert_eq!(msg.created(), msg.updated());

        let later = ts("2026-06-30T01:00:00Z");
        let edited = sample().with_updated(later);
        assert_eq!(edited.updated(), later);
        assert_ne!(edited.created(), edited.updated());
    }

    #[test]
    fn debug_redacts() {
        let rendered = format!("{:?}", sample());
        assert!(
            !rendered.contains("SECRET-BODY-xyz"),
            "body leaked: {rendered}"
        );
        // Non-secret structure is still present, including the kind marker.
        assert!(rendered.contains("NormalizedMessage"));
        assert!(rendered.contains("block_count"));
        assert!(rendered.contains("kind"));
        assert!(rendered.contains("Authored"));
    }

    #[test]
    fn new_defaults_authored_and_with_kind_overrides() {
        assert_eq!(sample().kind(), MessageKind::Authored);
        assert_eq!(
            sample().with_kind(MessageKind::Event).kind(),
            MessageKind::Event
        );
    }
}
