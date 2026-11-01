//! `CandidateFilters::admits`.

use super::candidate_filters::CandidateFilters;
use crate::shared::{Language, NodeKind};
use crate::tools::search::query::FieldFilters;

#[test]
fn empty_filters_admit_everything() {
    let all = CandidateFilters::default();
    assert!(all.admits(NodeKind::File, Language::Cobol, "", ""));
}

#[test]
fn kinds_languages_and_field_filters_all_have_to_pass() {
    let filters = CandidateFilters {
        kinds: vec![NodeKind::Function, NodeKind::Method],
        languages: vec![Language::Rust],
        fields: Some(FieldFilters {
            paths: vec!["src/".into()],
            names: vec!["user".into()],
        }),
    };
    assert!(filters.admits(NodeKind::Method, Language::Rust, "getUser", "src/a.rs"));
    assert!(!filters.admits(NodeKind::Class, Language::Rust, "getUser", "src/a.rs"));
    assert!(!filters.admits(NodeKind::Method, Language::Go, "getUser", "src/a.rs"));
    assert!(!filters.admits(NodeKind::Method, Language::Rust, "getItem", "src/a.rs"));
    assert!(!filters.admits(NodeKind::Method, Language::Rust, "getUser", "lib/a.rs"));
}
