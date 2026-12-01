//! `project register` through the built binary, against a state dir in a temporary folder.

use crate::process_slot::process_slot;
use ::builder::registry::{project_layer_of, registered_project_of, ProjectKind, ProjectLayer, PROJECT_FLAG_PINNED};
use ::shared::test_support::TempDir;
use std::process::Command;

#[test]
fn zit_register_records_the_layer_refuses_another_base_and_does_not_pin() {
    let _slot = process_slot(false);
    let fixture = TempDir::new("project-register");
    let state = fixture.path.join("state");
    let folder = fixture.path.join("folder");
    let base = fixture.path.join("base");
    let other = fixture.path.join("other");
    for dir in [&folder, &base, &other] {
        std::fs::create_dir(dir).unwrap();
    }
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

    let second = register(&other);
    assert_eq!(second.status.code(), Some(1));
    let stderr = String::from_utf8(second.stderr).unwrap();
    assert!(stderr.contains(&format!("{canonical_folder} is registered as an overlay over {canonical_base}")), "{stderr}");
    assert_eq!(project_layer_of(&state, &folder), expected);
    assert_eq!(registered_project_of(&state, &folder).unwrap().flags & PROJECT_FLAG_PINNED, 0);
}
