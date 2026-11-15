use super::init_data_dir_notice;
use std::path::Path;

#[test]
fn matching_default_or_configured_names_need_no_notice() {
    for name in [".codegraph", ".custom"] {
        assert_eq!(init_data_dir_notice(&Path::new("/project").join(name), name), None);
    }
}

#[test]
fn rit_a_different_owner_selected_name_prints_the_pinned_wsl_explanation() {
    assert_eq!(init_data_dir_notice(Path::new("/project/.codegraph-wsl"), ".codegraph").unwrap(),
        "The index is in .codegraph-wsl/: this project is on a Windows drive, so WSL keeps its own index \
         rather than share .codegraph/ with CodeGraph on Windows. Set CODEGRAPH_DIR to choose the name yourself.");
}
