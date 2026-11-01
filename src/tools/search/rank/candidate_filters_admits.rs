//! `CandidateFilters::admits`.

use super::candidate_filters::CandidateFilters;
use crate::shared::{Language, NodeKind};
use crate::tools::search::query::passes_field_filters;

impl CandidateFilters {
    /// Whether a node with these columns passes: its kind among `kinds` and its language among `languages` (each
    /// when not empty), and the field filters (`passes_field_filters`) when there are any.
    pub fn admits(&self, kind: NodeKind, language: Language, name: &str, file_path: &str) -> bool {
        (self.kinds.is_empty() || self.kinds.contains(&kind))
            && (self.languages.is_empty() || self.languages.contains(&language))
            && self
                .fields
                .as_ref()
                .is_none_or(|f| passes_field_filters(name, file_path, f))
    }
}
