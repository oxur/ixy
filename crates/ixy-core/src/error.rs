//! Errors produced while normalizing a raw source record.

use crate::ids::IdError;

/// An error encountered while normalizing a raw record into a
/// [`NormalizedMessage`](crate::NormalizedMessage).
///
/// The normalizers take an **open-union** posture toward the source schema —
/// unknown and absent fields are tolerated, not rejected — so these variants
/// cover only genuine malformation: unparseable JSON, an unparseable timestamp,
/// a required field truly absent, or an invalid identifier.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum NormalizeError {
    /// The record's JSON could not be parsed.
    #[error("invalid JSON record")]
    Json(#[from] serde_json::Error),

    /// A timestamp field could not be parsed into an instant.
    #[error("invalid timestamp")]
    Timestamp(#[from] jiff::Error),

    /// A field required to build a message was absent from the record.
    #[error("record missing required field `{field}`")]
    MissingField {
        /// The absent field, in its source spelling (e.g. `sessionId`).
        field: &'static str,
    },

    /// An identifier field held an invalid (e.g. empty) value.
    #[error("invalid identifier")]
    Id(#[from] IdError),
}
