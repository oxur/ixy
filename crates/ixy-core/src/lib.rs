//! `ixy-core` — the normalized record model for the `ixy` conversation corpus.
//!
//! `ixy` recovers **I(X;Y)** between a query and a personal LLM conversation
//! history that spans two very different stores: Claude Code's per-session JSONL
//! and Claude Desktop's per-account export. This crate is the keystone that lets
//! everything downstream (classification, analysis, storage, indexing) build on
//! **one** record shape instead of two source schemas.
//!
//! The model follows the discovery synthesis on the `planning` branch
//! (`project01-mvp/arc01-discovery/slice03-corpus-map/artifacts/corpus-map.md`).
//! Alongside the record types it carries both source normalizers: the **Code normalizer**
//! ([`normalize_code_record`]) — a raw Claude Code JSONL record → a
//! [`NormalizedMessage`] or a classified [`CodeSidecar`] — and the **Desktop
//! normalizer** ([`normalize_desktop_conversation`]) — a Claude Desktop export
//! conversation → its [`NormalizedMessage`]s. Both feed one model; persistence
//! and merge live in later slices.
//!
//! # The model
//!
//! [`NormalizedMessage`] is the flagship type. It composes:
//!
//! - [`MessageId`] and the other validating id newtypes ([`SessionId`],
//!   [`AccountId`], [`ModelId`], [`MachineId`], [`BranchId`], [`Locator`]) — no
//!   bare-string ids (TD-03). Message times are `jiff::Timestamp` instants, not
//!   strings.
//! - [`Source`], [`Role`], and [`MessageKind`] (authored / context / event) —
//!   closed, `#[non_exhaustive]` taxonomies.
//! - [`Block`] — the unified content-block enum, whose [`Debug`] redacts bodies.
//! - [`Provenance`] — a **sparse union**: every source-specific dimension is
//!   optional, anchored by the always-present session/conversation id.
//! - [`Thread`] — source-agnostic threading; null-root (Code) and sentinel-root
//!   (Desktop) both collapse to one root shape.
//! - [`RawRef`] — a mandatory, non-lossy pointer back to the bedrock record.
//! - [`Corpus`] + [`MessageKey`] — the cross-source identity and the monotonic
//!   merge that reconciles both sources into one deduplicated set.
//! - [`Project`], [`Memory`], [`SessionMeta`] — the non-message corpus entities
//!   (surrounding context), each with its own [`RawRef`] and content-redacting
//!   `Debug`.
//!
//! # Invariants
//!
//! - **Non-lossy:** a [`NormalizedMessage`] cannot be built without a [`RawRef`].
//! - **Redaction:** [`Debug`] on messages and blocks never prints body content
//!   (message text, thinking, tool output may hold secrets/PII — design-doc §10).
//! - **Sparse provenance:** source-specific fields are `Option`, never faked.
//! - **No `unsafe`:** the crate forbids it (see the workspace lints).

#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![warn(rustdoc::missing_crate_level_docs)]
// Natural module/type pairings (`raw_ref::RawRef`, `message::NormalizedMessage`)
// read better than contorted names; the public API is flat via the re-exports
// below, so the repetition never reaches callers.
#![allow(clippy::module_name_repetitions)]

mod block;
mod code;
mod content;
mod corpus;
mod desktop;
mod entities;
mod error;
mod ids;
mod message;
mod provenance;
mod raw_ref;
mod taxonomy;
mod thread;

pub use block::Block;
pub use code::{
    CodeContext, CodeOutcome, CodeSidecar, collect_compaction_bridges, normalize_code_record,
};
pub use corpus::{Corpus, MessageKey};
pub use desktop::{SENTINEL_ROOT, normalize_desktop_conversation};
pub use entities::{
    Memory, Project, ProjectDoc, SessionMeta, extract_memory, extract_project, extract_session_meta,
};
pub use error::NormalizeError;
pub use ids::{
    AccountId, BranchId, DocId, IdError, Locator, MachineId, MessageId, ModelId, ProjectId,
    SessionId,
};
pub use message::NormalizedMessage;
pub use provenance::Provenance;
pub use raw_ref::RawRef;
pub use taxonomy::{MessageKind, Role, Source};
pub use thread::Thread;
