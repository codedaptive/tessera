mod integration {
    use super::super::run_project_pin::run_project_pin;
    use ::builder::registry::{list_registered_projects, register_project, registered_project_of, RegisterOptions};
    use ::cli_support::ASCII_GLYPHS;
    use ::shared::test_support::TempDir;
    use std::path::Path;
    use tool_support::project::test_project::TestProject;

    fn pin(state: &TempDir, cwd: &Path, path: &str) -> (i32, String, String) {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let status = run_project_pin(&state.path, cwd, path, &ASCII_GLYPHS, &mut out, &mut err);
        (status, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
    }

    #[test]
    fn rit_missing_directory_is_an_error_and_registers_nothing() {
        let state = TempDir::new("project-pin-missing");
        let expected = format!("[ERR] No such directory: {}/missing\n", state.path.display());
        assert_eq!(pin(&state, &state.path, "missing"), (1, String::new(), expected));
        assert!(list_registered_projects(&state.path).is_empty());
    }

    #[test]
    fn rit_a_directory_inside_an_index_pins_the_index_root() {
        let state = TempDir::new("project-pin-state");
        let project = TestProject::with_rows("project-pin-nested", &[], &[], &[], false);
        std::fs::create_dir(project.root().join("src")).unwrap();
        let root = project.root().display().to_string();
        assert_eq!(pin(&state, project.root(), "src"), (0, format!("[OK] Pinned {root}\n"), String::new()));
        let listed = list_registered_projects(&state.path);
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].root, root);
        assert_eq!(listed[0].flags & 1, 1);
    }

    #[test]
    fn rit_an_unindexed_directory_outside_git_pins_itself_with_no_common_dir() {
        let state = TempDir::new("project-pin-plain-state");
        let plain = TempDir::new("project-pin-plain");
        let expected = format!("[OK] Pinned {}\n", plain.path.display());
        assert_eq!(pin(&state, &state.path, &plain.path.display().to_string()), (0, expected, String::new()));
        let rec = registered_project_of(&state.path, &plain.path).unwrap();
        assert_eq!((rec.common_dir, rec.flags & 1), (None, 1));
    }

    #[test]
    fn rit_a_recorded_common_dir_is_kept() {
        let state = TempDir::new("project-pin-kept-state");
        let plain = TempDir::new("project-pin-kept");
        let opts = RegisterOptions { common_dir: Some("/recorded/.git".into()), ..RegisterOptions::default() };
        register_project(&state.path, &plain.path, &opts).unwrap();
        assert_eq!(pin(&state, &plain.path, ".").0, 0);
        let rec = registered_project_of(&state.path, &plain.path).unwrap();
        assert_eq!((rec.common_dir.as_deref(), rec.flags & 1), (Some("/recorded/.git"), 1));
    }

    /// Fork worktree-lifecycle-races.gate.test.ts:625-636 at 4fdda779: on a case-insensitive temp folder, pinning
    /// through a wrong-case spelling registers the root with its real case, pinned. Skipped where the temp folder is
    /// case-sensitive (the wrong-case spelling then names nothing), as the fork's `runIf` does.
    #[test]
    fn rit_a_wrong_case_spelling_pins_the_real_case_root() {
        let state = TempDir::new("project-pin-case-state");
        let workspace = TempDir::new("project-pin-case");
        std::fs::create_dir(workspace.join("CaseRepo")).unwrap();
        let wrong_case = workspace.join("caserepo");
        if !wrong_case.exists() {
            return;
        }
        let real = format!("{}/CaseRepo", workspace.path.display());
        let status = pin(&state, &state.path, &wrong_case.display().to_string());
        assert_eq!(status, (0, format!("[OK] Pinned {real}\n"), String::new()));
        let listed = list_registered_projects(&state.path);
        assert_eq!(listed.len(), 1);
        assert_eq!((listed[0].root.as_str(), listed[0].flags & 1), (real.as_str(), 1));
    }
}
