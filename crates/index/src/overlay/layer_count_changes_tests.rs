use super::folder_sparseness::FolderSparseness;
use super::layer_count_changes::layer_count_changes;
use crate::{NOT_INDEXED_IGNORED_PATHS_KEY, NOT_INDEXED_PASSED_OVER_KEY};
use ::source_files::ScanSkipStats;

#[test]
fn layer_count_changes_writes_removes_or_leaves_the_counts() {
    let mut stats = ScanSkipStats { ignored_paths: 2, ..ScanSkipStats::default() };
    stats.unsupported_by_extension.insert(".xyz".to_string(), 3);
    // (row, sparseness, the pairs written, the keys removed)
    #[rustfmt::skip]
    let rows: [(&str, FolderSparseness, Vec<(&str, String)>, &[&str]); 3] = [
        ("whole writes both counts", FolderSparseness::Whole,
            vec![(NOT_INDEXED_IGNORED_PATHS_KEY, "2".to_string()), (NOT_INDEXED_PASSED_OVER_KEY, "3".to_string())], &[]),
        ("sparse removes both counts", FolderSparseness::Sparse,
            vec![], &[NOT_INDEXED_IGNORED_PATHS_KEY, NOT_INDEXED_PASSED_OVER_KEY]),
        ("unknown leaves them as they were", FolderSparseness::Unknown, vec![], &[]),
    ];
    for (row, sparseness, written, removed) in rows {
        let (counts, removing) = layer_count_changes(sparseness, &stats);
        assert_eq!(counts, written, "{row}");
        assert_eq!(removing, removed, "{row}");
    }
}
