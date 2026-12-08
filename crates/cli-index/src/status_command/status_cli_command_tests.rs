mod integration {
    use super::super::status_cli_command::StatusCliCommand;
    use cli_support::{GlyphChoice, ASCII_GLYPHS};
    use index::{index_repo, IndexOptions, NoSearchSink};
    use server_core::projects::OpenProjects;
    use server_core::protocol::{CliCommand, CliCommandAnswer, CliCommandCall, CliCommandRequest};
    use shared::test_support::TempDir;
    use std::path::Path;
    use std::sync::Arc;
    use store::{location::database_path, Store};
    use tool_support::project::open_indexed_project;

    /// A project of one source file, indexed.
    fn indexed() -> TempDir {
        let dir = TempDir::new("status-cli-command");
        std::fs::create_dir(dir.path.join("src")).unwrap();
        std::fs::write(dir.path.join("src/app.ts"), "export const x = 1;\n").unwrap();
        let store = Store::open_writer(&database_path(&dir.path)).unwrap();
        let options = IndexOptions { threads: 1, ..IndexOptions::default() };
        assert!(index_repo(&dir.path, &store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
        store.close().unwrap();
        dir
    }

    fn answer(root: &Path, args: &[&str]) -> CliCommandAnswer {
        let request = CliCommandRequest {
            command: "status".into(),
            args: args.iter().map(|arg| arg.to_string()).collect(),
            launch_dir: root.to_path_buf(),
            start: root.to_path_buf(),
            start_is_root: false,
            glyphs: serde_json::json!(GlyphChoice::of(&ASCII_GLYPHS)),
            env: Default::default(),
            stdin: None,
        };
        let projects = Arc::new(OpenProjects::new(Arc::new(open_indexed_project), None));
        StatusCliCommand.answer(&CliCommandCall { request: &request, index_root: root.to_path_buf(), projects, fresh_sync: None })
    }

    #[test]
    fn zit_status_is_answered_from_the_index_root() {
        let dir = indexed();
        let root = dir.path.display().to_string();

        let text = answer(&dir.path, &[]);
        assert_eq!((text.exit_code, text.stderr.as_str()), (0, ""), "{text:?}");
        assert!(text.stdout.starts_with("\nCodeGraph Status\n\n"), "{text:?}");
        assert!(text.stdout.contains(&format!("Project: {root}\n")), "{text:?}");
        assert!(text.stdout.contains("Nodes by Kind:"), "{text:?}");

        let json = answer(&dir.path, &["-j"]);
        assert_eq!((json.exit_code, json.stderr.as_str()), (0, ""), "{json:?}");
        assert_eq!(json.stdout.lines().count(), 1, "{json:?}");
        let value: serde_json::Value = serde_json::from_str(&json.stdout).unwrap();
        assert_eq!(
            (&value["initialized"], &value["projectPath"], &value["fileCount"]),
            (&serde_json::json!(true), &serde_json::json!(root), &serde_json::json!(1)),
            "{value}"
        );
        assert!(!value["version"].as_str().unwrap().is_empty(), "{value}");
        assert_eq!(value["indexState"][0]["folder"], serde_json::json!(root), "{value}");
        assert_eq!(value["indexState"].as_array().map(Vec::len), Some(1), "{value}");
        let state = &value["indexState"][0];
        let revision = state["revision"].as_str().unwrap_or("no revision");
        let index_line = format!("Index: {revision} write {}", state["writes"]);
        assert_eq!(text.stdout.lines().last(), Some(index_line.as_str()), "{text:?}");

        let empty = TempDir::new("status-cli-command-empty");
        let missing = answer(&empty.path, &[]);
        assert_eq!((missing.exit_code, missing.stdout.as_str()), (1, ""), "{missing:?}");
        assert!(
            missing.stderr.starts_with("[ERR] Failed to get status: Could not open the CodeGraph database at"),
            "{missing:?}"
        );
    }
}
