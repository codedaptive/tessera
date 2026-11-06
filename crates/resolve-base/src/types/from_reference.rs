//! `UnresolvedRef::from_reference`: the resolver's form of an extractor reference.

use super::UnresolvedRef;
use crate::resolve::context::ResolutionContext;
use crate::shared::{Language, UnresolvedReference};

impl UnresolvedRef {
    /// Converts an extractor reference. A missing (or empty) `file_path` or a missing `language` is taken from the
    /// from-node; when that node is unknown they are `""` and `Language::Unknown`.
    pub fn from_reference(r: &UnresolvedReference, ctx: &dyn ResolutionContext) -> UnresolvedRef {
        let from = || ctx.get_node_by_id(&r.from_node_id);
        let file_path = match r.file_path.as_deref() {
            Some(path) if !path.is_empty() => path.to_string(),
            _ => from().map(|n| n.file_path).unwrap_or_default(),
        };
        let language = r
            .language
            .or_else(|| from().map(|n| n.language))
            .unwrap_or(Language::Unknown);
        UnresolvedRef {
            from_node_id: r.from_node_id.clone(),
            reference_name: r.reference_name.clone(),
            reference_kind: r.reference_kind,
            line: r.line,
            column: r.column,
            file_path,
            language,
            candidates: r.candidates.clone(),
            row_id: r.row_id,
            name_tail: None,
        }
    }
}
