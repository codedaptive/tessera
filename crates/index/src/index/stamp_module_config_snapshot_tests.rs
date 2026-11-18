mod integration {
    use ::repo_state::git::temp_dir;
    use ::resolve_base::module_config::MODULE_CONFIG_METADATA_KEY;
    use ::store::Store;

    use super::super::index_test_support::write;
    use super::super::stamp_module_config_snapshot::stamp_module_config_snapshot;

    #[test]
    fn zit_stamps_the_root_config_snapshot() {
        let dir = temp_dir("stamp-module-config");
        let root = dir.join("project");
        write(&root, "tsconfig.json", r#"{"compilerOptions":{"baseUrl":".","paths":{"@project/*":["src/*"]}}}"#);
        let store = Store::open_writer(&dir.join("index.db")).unwrap();
        stamp_module_config_snapshot(&store, &root, 1);
        let snapshot: serde_json::Value = serde_json::from_str(&store.metadata(MODULE_CONFIG_METADATA_KEY).unwrap().unwrap()).unwrap();
        assert!(snapshot["tsconfig.json"].as_str().is_some_and(|value| value != "absent"));
        assert_eq!(snapshot["jsconfig.json"], "absent");

        std::fs::remove_file(root.join("tsconfig.json")).unwrap();
        stamp_module_config_snapshot(&store, &root, 2);
        let snapshot: serde_json::Value = serde_json::from_str(&store.metadata(MODULE_CONFIG_METADATA_KEY).unwrap().unwrap()).unwrap();
        assert_eq!(snapshot["tsconfig.json"], "absent");
        assert_eq!(snapshot["jsconfig.json"], "absent");
        assert_eq!(snapshot["tsconfig.base.json"], "absent");
    }
}
