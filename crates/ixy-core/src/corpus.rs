//! Cross-source identity and the monotonic merge that reconciles both sources'
//! [`NormalizedMessage`]s into one deduplicated corpus.
//!
//! This is pure, in-memory logic — **no persistence** (that is arc04). The merge
//! is a single rule applied per key (a [`MessageKey`]): *later `updated` wins,
//! keep-existing on a tie.* From that one rule fall out all four required
//! properties:
//!
//! - **idempotent** — re-merging a batch changes nothing (equal `updated` is not
//!   *greater*, so the existing entry stays);
//! - **newer-wins** — a differing, later `updated` replaces (compared as
//!   `jiff::Timestamp` instants — the reason slice02·v1.3 went structured);
//! - **monotonic** — merge only inserts/updates, never removes, so a key absent
//!   from a later batch is retained (gone-from-export ≠ delete — the design's
//!   deletion inversion);
//! - **union across sources** — Code and Desktop uuids live in distinct
//!   [`Source`]-scoped key namespaces, so equal uuids from the two sources are
//!   two entries, never a collision.

use std::collections::HashMap;
use std::collections::hash_map::Entry;

use crate::ids::MessageId;
use crate::message::NormalizedMessage;
use crate::taxonomy::Source;

/// The cross-source identity of a message: its [`Source`] paired with its
/// [`MessageId`].
///
/// Source-scoping is what makes identity safe across sources — Code and Desktop
/// each mint their own uuids, so the same uuid string from the two sources is
/// two distinct keys, never a merge collision.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MessageKey {
    source: Source,
    id: MessageId,
}

impl MessageKey {
    /// Creates a key from a source and message id.
    #[must_use]
    pub fn new(source: Source, id: MessageId) -> Self {
        Self { source, id }
    }

    /// The source half of the key.
    #[must_use]
    pub fn source(&self) -> Source {
        self.source
    }

    /// The message-id half of the key.
    #[must_use]
    pub fn id(&self) -> &MessageId {
        &self.id
    }
}

/// A deduplicated, monotonically-merged set of [`NormalizedMessage`]s keyed by
/// [`MessageKey`].
///
/// Fold batches in with [`merge`](Corpus::merge) (or [`FromIterator`]); the
/// per-key rule is documented on [`insert`](Corpus::insert). Purely in-memory —
/// persistence is arc04's concern.
#[derive(Debug, Clone, Default)]
pub struct Corpus {
    messages: HashMap<MessageKey, NormalizedMessage>,
}

impl Corpus {
    /// Creates an empty corpus.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Merges one message: inserts it if the key is new, otherwise keeps
    /// whichever version has the later `updated` (ties keep the existing entry).
    ///
    /// This single rule is idempotent, newer-wins, and monotonic (it never
    /// removes). The keep-existing tiebreak covers the — practically
    /// non-occurring — same-key/same-`updated`/different-content case.
    pub fn insert(&mut self, message: NormalizedMessage) {
        match self.messages.entry(message.key()) {
            Entry::Occupied(mut existing) => {
                if message.updated() > existing.get().updated() {
                    existing.insert(message);
                }
            }
            Entry::Vacant(slot) => {
                slot.insert(message);
            }
        }
    }

    /// Merges a batch of messages, applying the [`insert`](Corpus::insert) rule
    /// to each. Batches from either source combine into the one keyed set.
    pub fn merge<I>(&mut self, batch: I)
    where
        I: IntoIterator<Item = NormalizedMessage>,
    {
        for message in batch {
            self.insert(message);
        }
    }

    /// Looks up a message by key.
    #[must_use]
    pub fn get(&self, key: &MessageKey) -> Option<&NormalizedMessage> {
        self.messages.get(key)
    }

    /// The number of distinct messages in the corpus.
    #[must_use]
    pub fn len(&self) -> usize {
        self.messages.len()
    }

    /// Whether the corpus is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.messages.is_empty()
    }

    /// Iterates the messages in the corpus (unordered).
    pub fn iter(&self) -> impl Iterator<Item = &NormalizedMessage> {
        self.messages.values()
    }
}

impl FromIterator<NormalizedMessage> for Corpus {
    fn from_iter<I: IntoIterator<Item = NormalizedMessage>>(iter: I) -> Self {
        let mut corpus = Self::new();
        corpus.merge(iter);
        corpus
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::block::Block;
    use crate::ids::{Locator, SessionId};
    use crate::provenance::Provenance;
    use crate::raw_ref::RawRef;
    use crate::taxonomy::Role;
    use crate::thread::Thread;

    /// Builds a synthetic message. `source` (via `raw_ref`) + `id` form the key;
    /// `updated` drives the merge; the body varies with `updated` so that
    /// same-key/different-`updated` messages are distinguishable content-wise.
    fn msg(source: Source, id: &str, updated: &str) -> NormalizedMessage {
        let created: jiff::Timestamp = "2026-06-01T00:00:00Z".parse().unwrap();
        NormalizedMessage::new(
            MessageId::new(id).unwrap(),
            Provenance::new(SessionId::new("s").unwrap()),
            Role::Human,
            vec![Block::Text {
                text: format!("body@{updated}"),
            }],
            Thread::root(),
            created,
            RawRef::new(source, Locator::new(format!("loc/{id}")).unwrap()),
        )
        .with_updated(updated.parse().unwrap())
    }

    #[test]
    fn mg_key_from_message_and_distinct_across_sources() {
        let code = msg(Source::Code, "u1", "2026-06-01T00:00:00Z");
        let desktop = msg(Source::Desktop, "u1", "2026-06-01T00:00:00Z");
        // key() reflects (source, id).
        assert_eq!(
            code.key(),
            MessageKey::new(Source::Code, MessageId::new("u1").unwrap())
        );
        // Same uuid, different source → different keys (no cross-source collision).
        assert_ne!(code.key(), desktop.key());
    }

    #[test]
    fn mg_idempotent() {
        let batch = || vec![msg(Source::Code, "a", "2026-06-01T00:00:00Z")];
        let mut corpus = Corpus::new();
        corpus.merge(batch());
        corpus.merge(batch());
        assert_eq!(corpus.len(), 1, "same batch twice → one entry");
    }

    #[test]
    fn mg_newer_wins() {
        let key = MessageKey::new(Source::Code, MessageId::new("a").unwrap());
        let mut corpus = Corpus::new();
        corpus.insert(msg(Source::Code, "a", "2026-06-01T00:00:00Z"));
        corpus.insert(msg(Source::Code, "a", "2026-06-02T00:00:00Z")); // newer
        assert_eq!(corpus.len(), 1);
        assert_eq!(
            corpus.get(&key).unwrap().updated(),
            "2026-06-02T00:00:00Z".parse().unwrap()
        );

        // An older update must NOT overwrite the newer entry.
        corpus.insert(msg(Source::Code, "a", "2026-05-01T00:00:00Z"));
        assert_eq!(
            corpus.get(&key).unwrap().updated(),
            "2026-06-02T00:00:00Z".parse().unwrap(),
            "older update should not win"
        );
    }

    #[test]
    fn mg_monotonic() {
        let a = MessageKey::new(Source::Code, MessageId::new("a").unwrap());
        let mut corpus = Corpus::new();
        corpus.merge(vec![msg(Source::Code, "a", "2026-06-01T00:00:00Z")]);
        // A later batch omits `a` and adds `b` — `a` must be retained.
        corpus.merge(vec![msg(Source::Code, "b", "2026-06-01T00:00:00Z")]);
        assert_eq!(corpus.len(), 2);
        assert!(corpus.get(&a).is_some(), "gone-from-batch is not a delete");
    }

    #[test]
    fn mg_union_sources() {
        let corpus: Corpus = [
            msg(Source::Code, "shared-uuid", "2026-06-01T00:00:00Z"),
            msg(Source::Desktop, "shared-uuid", "2026-06-01T00:00:00Z"),
        ]
        .into_iter()
        .collect();
        // Same uuid from two sources → two distinct entries.
        assert_eq!(corpus.len(), 2);
        assert!(
            corpus
                .get(&MessageKey::new(
                    Source::Code,
                    MessageId::new("shared-uuid").unwrap()
                ))
                .is_some()
        );
        assert!(
            corpus
                .get(&MessageKey::new(
                    Source::Desktop,
                    MessageId::new("shared-uuid").unwrap()
                ))
                .is_some()
        );
    }

    #[test]
    fn mg_tiebreak() {
        // Same key, same `updated`, genuinely different content → keep existing.
        let key = MessageKey::new(Source::Code, MessageId::new("a").unwrap());
        let same_updated = "2026-06-01T00:00:00Z";
        let mut corpus = Corpus::new();
        corpus.insert(msg(Source::Code, "a", same_updated)); // body "body@2026-06-01T00:00:00Z"

        // A collider with the same key + `updated` but a distinct body.
        let collider = NormalizedMessage::new(
            MessageId::new("a").unwrap(),
            Provenance::new(SessionId::new("s").unwrap()),
            Role::Human,
            vec![Block::Text {
                text: "DIFFERENT-CONTENT".into(),
            }],
            Thread::root(),
            "2026-06-01T00:00:00Z".parse().unwrap(),
            RawRef::new(Source::Code, Locator::new("loc/a").unwrap()),
        )
        .with_updated(same_updated.parse().unwrap());
        corpus.insert(collider);

        assert_eq!(corpus.len(), 1);
        // Read the block text directly (Debug redacts bodies) to check content.
        let kept = corpus.get(&key).unwrap();
        match &kept.blocks()[0] {
            Block::Text { text } => assert_eq!(
                text, "body@2026-06-01T00:00:00Z",
                "keep-existing on a same-`updated` tie"
            ),
            other => panic!("unexpected block: {other:?}"),
        }
    }
}
