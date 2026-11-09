use super::detect_framework_names::detect_framework_names;
use super::index_test_support::write;
use ::repo_state::git::fake_git::temp_dir;

#[test]
fn detects_frameworks_in_registry_order_from_project_files() {
    let root = temp_dir("detect-frameworks");
    write(&root, "Cargo.toml", "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n");
    write(&root, "Package.swift", "// vapor\n");
    write(&root, "Sources/App.swift", "import SwiftUI\n");
    let files = vec!["Cargo.toml".into(), "Package.swift".into(), "Sources/App.swift".into()];
    // The registry has no Rust framework, so Cargo.toml detects nothing.
    assert_eq!(detect_framework_names(&root, &files), ["swiftui", "vapor"]);
}

#[test]
fn empty_project_detects_no_frameworks() {
    let root = temp_dir("detect-frameworks-empty");
    assert!(detect_framework_names(&root, &[]).is_empty());
}
