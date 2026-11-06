//! `CandidateFilters::admits`.

use super::candidate_filters::CandidateFilters;
use ::shared::Language;
use ::shared::NodeKind;
use crate::search::query::passes_field_filters;

impl CandidateFilters {
    /// Whether a node passes the kind, language and field filters (`passes_field_filters`). Empty kinds admit all
    /// only without `unknown_kind`; otherwise only listed kinds pass. Empty languages admit every language.
    pub fn admits(&self, kind: NodeKind, language: Language, name: &str, file_path: &str) -> bool {
        ((self.kinds.is_empty() && !self.unknown_kind) || self.kinds.contains(&kind))
            && (self.languages.is_empty() || self.languages.contains(&language))
            && self
                .fields
                .as_ref()
                .is_none_or(|f| passes_field_filters(name, file_path, f))
    }
}
