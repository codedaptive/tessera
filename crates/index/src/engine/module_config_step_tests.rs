mod integration {
    use std::time::Instant;

    use ::resolve::synthesis::SYNTHESIS_PENDING_KEY;
    use ::resolve_base::module_config::MODULE_CONFIG_METADATA_KEY;
    use ::shared::EdgeKind;
    use ::store::Store;

    use super::super::engine_test_support::{built, call, hand_store, node, put};
    use super::super::module_config_step::module_config_step;
    use super::super::sync_run::SyncRun;
    use crate::IndexOptions;

    const CONFIG_A: &str = r#"{"compilerOptions":{"baseUrl":".","paths":{"@project/*":["packages/a/*"]}}}"#;
    const CONFIG_B: &str = r#"{"compilerOptions":{"baseUrl":".","paths":{"@project/*":["packages/b/*"]}}}"#;
    const LOGGER: &str = "export class Logger { info() {} }\n";

    fn info_targets(store: &Store) -> Vec<(String, String)> {
        let callers: Vec<_> = store.nodes_by_file("src/use.ts").unwrap().into_iter()
            .filter(|node| node.name == "run").collect();
        assert_eq!(callers.len(), 1);
        store.edges_out_of(&[&callers[0].id], &[EdgeKind::Calls]).unwrap().into_iter()
            .filter_map(|edge| store.node_by_id(&edge.target).unwrap())
            .filter(|node| node.name == "info")
            .map(|node| (node.file_path, node.qualified_name))
            .collect()
    }

    #[test]
    fn zit_first_sync_records_a_snapshot_and_reopens_nothing() {
        let nodes = [node("a", "a.rs", "a", 1), node("b", "b.rs", "b", 1)];
        let edges = [call("a", "b", Some("b"))];
        let (root, store) = hand_store("config-first-sync", &nodes, &edges);
        put(&root, "tsconfig.json", CONFIG_A);
        assert_eq!(store.metadata(MODULE_CONFIG_METADATA_KEY).unwrap(), None);
        let before = store.counts().unwrap();
        assert_eq!(before.edges, 1);
        assert_eq!(before.pending_references, 0);
        let options = IndexOptions::default();
        let run = SyncRun { root: &root, store: &store, options: &options, indexed_at: 2, cancel: None, started: Instant::now() };
        let mut pending = false;
        assert!(!module_config_step(&run, &mut pending).unwrap());
        let snapshot: serde_json::Value = serde_json::from_str(&store.metadata(MODULE_CONFIG_METADATA_KEY).unwrap().unwrap()).unwrap();
        assert!(snapshot["tsconfig.json"].as_str().is_some_and(|value| value != "absent"));
        assert!(!pending);
        let after = store.counts().unwrap();
        assert_eq!(after.edges, before.edges);
        assert_eq!(after.pending_references, 0);
    }

    #[test]
    fn zit_a_moved_config_reopens_the_language_and_marks_synthesis() {
        let (root, store) = built("config-step-reopen", &[
            ("package.json", "{}"),
            ("packages/a/package.json", r#"{"name":"a"}"#),
            ("packages/b/package.json", r#"{"name":"b"}"#),
            ("packages/a/logger.ts", LOGGER),
            ("packages/b/logger.ts", LOGGER),
            ("tsconfig.json", CONFIG_A),
            ("src/use.ts", "import { Logger } from '@project/logger';\nexport function run() {\n const logger = new Logger();\n logger.info();\n}\n"),
        ]);
        assert_eq!(info_targets(&store), [("packages/a/logger.ts".into(), "Logger::info".into())]);
        let before = store.metadata(MODULE_CONFIG_METADATA_KEY).unwrap().unwrap();
        put(&root, "tsconfig.json", CONFIG_B);
        let options = IndexOptions::default();
        let run = SyncRun { root: &root, store: &store, options: &options, indexed_at: 2, cancel: None, started: Instant::now() };
        let mut pending = false;
        assert!(module_config_step(&run, &mut pending).unwrap());
        assert!(pending);
        assert_eq!(store.metadata(SYNTHESIS_PENDING_KEY).unwrap().as_deref(), Some("1"));
        assert!(store.counts().unwrap().pending_references > 0);
        assert!(info_targets(&store).is_empty());
        assert_ne!(store.metadata(MODULE_CONFIG_METADATA_KEY).unwrap().unwrap(), before);
    }
}
