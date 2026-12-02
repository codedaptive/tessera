//! `project register` through `project_command` over git working copies and a real registry.
//! `worktree` is also the fixture of `project_register`: a linked working copy `wt` beside the repository `repo`.

use crate::process_slot::process_slot;
use crate::repo::Repo;
use ::builder::registry::{list_registered_projects, project_layer_of, register_project, registered_project_of, ProjectKind, ProjectLayer, RegisterOptions};
use ::cli_support::{ServeEnv, ASCII_GLYPHS};
use std::path::PathBuf;
use std::process::Command;

pub(crate) fn worktree(tag: &str) -> (Repo, PathBuf) {
    let repo = Repo::new(tag);
    assert!(Command::new("git")
        .args(["worktree", "add", "-q", "--detach", "../wt"])
        .current_dir(repo.repo())
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .status().unwrap().success());
    let folder = repo.dir.join("wt");
    (repo, folder)
}

#[test]
fn rit_project_register_command() {
    let _slot = process_slot(false);
    let mut failures = Vec::new();
    for case in ["over a working copy", "relative base", "recorded common dir", "missing folder", "missing base"] {
        let result = std::panic::catch_unwind(|| {
            let (repo, wt) = worktree(&format!("register-over-{}", case.replace(' ', "-")));
            let state = repo.dir.join("state");
            let folder = if case == "missing folder" { repo.dir.join("missing-folder") } else { wt };
            let base = match case {
                "missing base" => repo.dir.join("missing-base"),
                _ => repo.repo(),
            };
            let root = folder.display().to_string();
            let base_string = base.display().to_string();
            let common_dir = if case == "recorded common dir" {
                register_project(&state, &folder, &RegisterOptions {
                    common_dir: Some("/recorded/.git".into()),
                    kind: Some(ProjectKind::Overlay),
                    base: Some(base_string.clone()),
                    ..RegisterOptions::default()
                }).unwrap();
                "/recorded/.git".to_string()
            } else {
                std::fs::canonicalize(repo.repo().join(".git")).unwrap().display().to_string()
            };
            let args = vec!["register".into(), root.clone(), "--base".into(),
                if case == "relative base" { "repo".into() } else { base_string.clone() }];
            let (mut out, mut err) = (Vec::new(), Vec::new());
            let code = ::cli_host::project_command(
                &args, &repo.dir,
                &ServeEnv { state_dir: Some(state.to_str().unwrap().into()), ..ServeEnv::default() },
                &ASCII_GLYPHS, &mut out, &mut err,
            );
            let expected_error = match case {
                "missing folder" => Some(format!("No such directory: {root}")),
                "missing base" => Some(format!("No such directory: {base_string}")),
                _ => None,
            };
            let actual = (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap());
            if let Some(error) = expected_error {
                assert_eq!(actual, (1, String::new(), format!("[ERR] {error}\n")), "{case}");
                assert!(list_registered_projects(&state).is_empty(), "{case}");
                assert_eq!(project_layer_of(&state, &folder), None, "{case}");
            } else {
                assert_eq!(actual, (0, format!("[OK] Registered {root} over {base_string}\n"), String::new()), "{case}");
                assert_eq!(project_layer_of(&state, &folder), Some(ProjectLayer { root, kind: ProjectKind::Overlay, base: base_string }), "{case}");
                assert_eq!(registered_project_of(&state, &folder).unwrap().common_dir, Some(common_dir), "{case}");
            }
        });
        if result.is_err() {
            failures.push(case);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
