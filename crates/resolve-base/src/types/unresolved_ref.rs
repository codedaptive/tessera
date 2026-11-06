//! `UnresolvedRef`: a reference ready to resolve, its file and language filled in.

use ::shared::Language;
use ::shared::ReferenceKind;

/// An unresolved reference as the resolver sees it (the fork's `UnresolvedRef`): unlike the extractor's
/// `UnresolvedReference`, the file and language are always present.
#[derive(Debug, Clone, PartialEq)]
pub struct UnresolvedRef {
    /// Id of the node that contains the reference.
    pub from_node_id: String,
    /// The name being referenced.
    pub reference_name: String,
    /// What kind of reference it is.
    pub reference_kind: ReferenceKind,
    /// Line of the reference.
    pub line: u32,
    /// Column of the reference.
    pub column: u32,
    /// File where the reference occurs.
    pub file_path: String,
    /// Language of that file.
    pub language: Language,
    /// Qualified names it might resolve to.
    pub candidates: Option<Vec<String>>,
    /// The `unresolved_refs.id` when loaded from the database.
    pub row_id: Option<i64>,
    /// The tail a failed ref is parked under, when it is not the one its name gives.
    pub name_tail: Option<String>,
}
