//! `project register` through the built binary, against a state dir in a temporary folder.

use crate::process_slot::process_slot;
use crate::project_register_command::worktree;
use ::builder::registry::{project_layer_of, registered_project_of, ProjectKind, ProjectLayer, PROJECT_FLAG_PINNED};
use std::process::Command;

#[test]
fn rit_register_records_the_layer_refuses_another_base_and_does_not_pin() {
    let _slot = process_slot(false);
    let (fixture, folder) = worktree("project-register-binary");
    let state = fixture.dir.join("state");
    let base = fixture.repo();
    let other = fixture.dir.join("other");
    assert!(Command::new("git")
        .args(["worktree", "add", "-q", "--detach", "../other"])
        .current_dir(&base)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .status().unwrap().success());
    let canonical_folder = std::fs::canonicalize(&folder).unwrap().display().to_string();
    let canonical_base = std::fs::canonicalize(&base).unwrap().display().to_string();
    let expected = Some(ProjectLayer { root: canonical_folder.clone(), kind: ProjectKind::Overlay, base: canonical_base.clone() });
    let register = |base: &std::path::Path| {
        Command::new(env!("CARGO_BIN_EXE_tessera"))
            .arg("project")
            .arg("register")
            .arg(&folder)
            .arg("--base")
            .arg(base)
            .env("CODEGRAPH_STATE_DIR", &state)
            .output()
            .unwrap()
    };
    let first = register(&base);
    assert_eq!(first.status.code(), Some(0), "stderr: {}", String::from_utf8_lossy(&first.stderr));
    assert_eq!(project_layer_of(&state, &folder), expected);
    assert_eq!(registered_project_of(&state, &folder).unwrap().common_dir, Some(std::fs::canonicalize(base.join(".git")).unwrap().display().to_string()));

    let second = register(&other);
    assert_eq!(second.status.code(), Some(1));
    let stderr = String::from_utf8(second.stderr).unwrap();
    assert!(stderr.contains(&format!("{canonical_folder} is registered as an overlay over {canonical_base}")), "{stderr}");
    assert_eq!(project_layer_of(&state, &folder), expected);
    assert_eq!(registered_project_of(&state, &folder).unwrap().flags & PROJECT_FLAG_PINNED, 0);
}
