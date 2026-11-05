use std::path::Path;

use super::detection_context::DetectionContext;

#[test]
fn a_context_keeps_the_root_and_the_scanned_files() {
    let root = Path::new("/project");
    let files = vec!["a.swift".to_string(), "b.swift".to_string()];
    let context = DetectionContext { root, files: &files };
    assert_eq!(context.root, root);
    assert_eq!(context.files, files);
}
