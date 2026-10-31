//! The outermost package folder containing a file.

use super::workspace_package_dir_of::workspace_package_dir_of;
use super::workspace_packages::WorkspacePackages;

fn ws() -> WorkspacePackages {
    let mut ws = WorkspacePackages::default();
    ws.by_name.insert("outer".into(), "packages/outer".into());
    ws.by_name
        .insert("inner".into(), "packages/outer/inner".into());
    ws.scoped_by_name.insert(
        "apps/a".into(),
        [("shared".to_string(), "libs/shared".to_string())].into(),
    );
    ws
}

#[test]
fn the_outermost_package_wins_when_packages_nest() {
    assert_eq!(
        workspace_package_dir_of(&ws(), "packages/outer/inner/src/a.ts").as_deref(),
        Some("packages/outer")
    );
    assert_eq!(
        workspace_package_dir_of(&ws(), "packages/outer/a.ts").as_deref(),
        Some("packages/outer")
    );
}

#[test]
fn path_dependency_targets_count_and_other_files_have_none() {
    assert_eq!(
        workspace_package_dir_of(&ws(), "libs/shared/x.ts").as_deref(),
        Some("libs/shared")
    );
    assert_eq!(
        workspace_package_dir_of(&ws(), "packages/outer-two/a.ts"),
        None
    );
    assert_eq!(workspace_package_dir_of(&ws(), "src/a.ts"), None);
}
