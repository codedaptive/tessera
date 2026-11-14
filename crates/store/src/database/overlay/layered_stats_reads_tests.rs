use super::overlay_fixture_tests::fixture;
use crate::StatsReads;

#[test]
fn totals_respect_additional_shadowed_paths() {
    let f = fixture("merged-stats-totals");
    for paths in [&[][..], &["a.ts"][..], &["b.ts"][..], &["a.ts", "b.ts"][..]] {
        assert_eq!(f.layer.search_totals(paths).unwrap(), f.oracle.search_totals(paths).unwrap());
    }
}

#[test]
fn term_counts_respect_additional_shadowed_paths() {
    let f = fixture("merged-stats-terms");
    for paths in [&[][..], &["a.ts"][..], &["b.ts"][..]] {
        assert_eq!(f.layer.term_document_counts(&["match", "missing"], paths).unwrap(), f.oracle.term_document_counts(&["match", "missing"], paths).unwrap());
    }
}

#[test]
fn prefix_counts_respect_additional_shadowed_paths() {
    let f = fixture("merged-stats-prefixes");
    for paths in [&[][..], &["a.ts"][..], &["b.ts"][..]] {
        assert_eq!(f.layer.prefix_document_counts(&["", "mat", "missing"], paths).unwrap(), f.oracle.prefix_document_counts(&["", "mat", "missing"], paths).unwrap());
    }
}
