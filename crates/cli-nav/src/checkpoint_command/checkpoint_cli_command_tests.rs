mod integration {
    use super::super::checkpoint_cli_command::CheckpointCliCommand;
    use cli_support::{GlyphChoice, ASCII_GLYPHS};
    use index::{index_repo, IndexOptions};
    use search::search::corpus::SearchWriter;
    use server_core::projects::OpenProjects;
    use server_core::protocol::{CliCommand, CliCommandAnswer, CliCommandCall, CliCommandRequest, FreshSync, FreshSyncError};
    use shared::test_support::TempDir;
    use std::path::Path;
    use std::sync::Arc;
    use store::{location::database_path, Store};
    use tool_support::project::open_indexed_project;

    /// A builder handle that must not be asked: the index is already fresh.
    struct NoSyncExpected;

    impl FreshSync for NoSyncExpected {
        fn sync_now(&self, _: &Path) -> Result<usize, FreshSyncError> {
            unreachable!("nothing is pending, so nothing syncs")
        }
    }

    fn indexed() -> TempDir {
        let dir = TempDir::new("checkpoint-cli-command");
        std::fs::create_dir(dir.path.join("src")).unwrap();
        std::fs::write(dir.path.join("src/app.ts"), "export const x = 1;\n").unwrap();
        let db = database_path(&dir.path);
        let store = Store::open_writer(&db).unwrap();
        let mut sidecar = SearchWriter::open(&db).unwrap();
        let options = IndexOptions { threads: 1, ..IndexOptions::default() };
        assert!(index_repo(&dir.path, &store, &options, &mut sidecar, &mut |_| {}, None).unwrap().success);
        store.close().unwrap();
        dir
    }

    fn answer(root: &Path, args: &[&str], fresh_sync: Option<&dyn FreshSync>) -> CliCommandAnswer {
        let request = CliCommandRequest {
            command: "checkpoint".into(),
            args: args.iter().map(|arg| arg.to_string()).collect(),
            launch_dir: root.to_path_buf(),
            start: root.to_path_buf(),
            start_is_root: false,
            glyphs: serde_json::json!(GlyphChoice::of(&ASCII_GLYPHS)),
            env: Default::default(),
            stdin: None,
        };
        let projects = Arc::new(OpenProjects::new(Arc::new(open_indexed_project), None));
        CheckpointCliCommand.answer(&CliCommandCall { request: &request, index_root: root.to_path_buf(), projects, fresh_sync })
    }

    #[test]
    fn zit_checkpoint_is_answered_from_the_index_root() {
        let dir = indexed();
        let read = answer(&dir.path, &["-j"], None);
        assert_eq!((read.exit_code, read.stderr.as_str()), (0, ""), "{read:?}");
        let json: serde_json::Value = serde_json::from_str(read.stdout.trim_end()).unwrap();
        assert_eq!((json["pending"].clone(), json["fresh"].clone()), (serde_json::json!(0), serde_json::json!(true)));
        let fresh = answer(&dir.path, &["--fresh", "-j"], Some(&NoSyncExpected));
        assert_eq!((fresh.exit_code, fresh.stderr.as_str()), (0, ""), "{fresh:?}");
        let no_builder = answer(&dir.path, &["--fresh"], None);
        assert_eq!(no_builder, CliCommandAnswer {
            stdout: String::new(),
            stderr: format!("{} Checkpoint failed: this session holds the index read-only\n", ASCII_GLYPHS.err),
            exit_code: 1,
        });
    }
}
