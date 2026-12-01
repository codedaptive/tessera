mod integration {
    use super::super::run_project_register::run_project_register;
    use ::builder::registry::{list_registered_projects, project_layer_of, register_project, registered_project_of, ProjectKind, ProjectLayer, RegisterOptions};
    use ::cli_support::ASCII_GLYPHS;
    use ::shared::test_support::TempDir;
    use std::process::Command;

    #[test]
    fn rit_run_project_register() {
        for case in ["missing folder", "missing base", "success", "relative base", "recorded common dir", "git common dir"] {
            let fixture = TempDir::new("project-register-run");
            let state = fixture.path.join("state");
            let folder = fixture.path.join("folder");
            let base = fixture.path.join("base");
            if case != "missing folder" {
                std::fs::create_dir(&folder).unwrap();
            }
            if case != "missing base" {
                std::fs::create_dir(&base).unwrap();
            }
            let expected_common_dir = match case {
                "recorded common dir" => {
                    let opts = RegisterOptions {
                        common_dir: Some("/recorded/.git".into()),
                        kind: Some(ProjectKind::Overlay),
                        base: Some(std::fs::canonicalize(&base).unwrap().to_string_lossy().into_owned()),
                        ..RegisterOptions::default()
                    };
                    register_project(&state, &folder, &opts).unwrap();
                    Some("/recorded/.git".to_string())
                }
                "git common dir" => {
                    assert!(Command::new("git")
                        .args(["init", "--quiet"])
                        .current_dir(&folder)
                        .env_remove("GIT_DIR")
                        .env_remove("GIT_WORK_TREE")
                        .status()
                        .unwrap()
                        .success(), "{case}");
                    Some(std::fs::canonicalize(folder.join(".git")).unwrap().to_string_lossy().into_owned())
                }
                _ => None,
            };
            let base_arg = if case == "relative base" { "base" } else { base.to_str().unwrap() };
            let (mut out, mut err) = (Vec::new(), Vec::new());
            let code = run_project_register(&state, &fixture.path, "folder", base_arg, ProjectKind::Overlay, &ASCII_GLYPHS, &mut out, &mut err);
            let out = String::from_utf8(out).unwrap();
            let err = String::from_utf8(err).unwrap();
            if case.starts_with("missing") {
                let missing = if case == "missing folder" { &folder } else { &base };
                assert_eq!((code, out, err), (1, String::new(), format!("[ERR] No such directory: {}\n", missing.display())), "{case}");
                assert!(list_registered_projects(&state).is_empty(), "{case}");
                assert_eq!(project_layer_of(&state, &folder), None, "{case}");
            } else {
                let root = std::fs::canonicalize(&folder).unwrap().display().to_string();
                let base = std::fs::canonicalize(&base).unwrap().display().to_string();
                assert_eq!((code, out, err), (0, format!("[OK] Registered {root} over {base}\n"), String::new()), "{case}");
                assert_eq!(project_layer_of(&state, &folder), Some(ProjectLayer { root, kind: ProjectKind::Overlay, base }), "{case}");
                assert_eq!(registered_project_of(&state, &folder).unwrap().common_dir, expected_common_dir, "{case}");
            }
        }
    }
}
