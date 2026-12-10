//! `configured_code_graph_dir_name`: the `CCTING_DIR` override and what it refuses.

use super::configured_code_graph_dir_name::configured_code_graph_dir_name as code_graph_dir_name;

#[test]
fn unset_or_blank_is_the_default() {
    assert_eq!(code_graph_dir_name(None), ".ccting");
    assert_eq!(code_graph_dir_name(Some("")), ".ccting");
    assert_eq!(code_graph_dir_name(Some("   ")), ".ccting");
}

#[test]
fn a_plain_folder_name_is_taken_trimmed() {
    assert_eq!(
        code_graph_dir_name(Some(".ccting-win")),
        ".ccting-win"
    );
    assert_eq!(code_graph_dir_name(Some("  .cg  ")), ".cg");
}

#[test]
fn anything_that_is_not_one_plain_folder_name_is_ignored() {
    for raw in [".", "..", "a/b", "a\\b", "/abs", "x..y"] {
        assert_eq!(code_graph_dir_name(Some(raw)), ".ccting", "{raw}");
    }
}
