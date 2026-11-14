mod integration {
    use super::super::suspects_command::suspects_command;
    use cli_support::ASCII_GLYPHS;
    use shared::{test_support::TempDir, Edge, EdgeKind, Language, NodeKind};
    use std::path::Path;
    use tool_suspects::handlers::suspects::handle_suspects;
    use tool_support::project::test_project::{node, TestProject};

    fn run(args: &[&str], cwd: &Path) -> (i32, String, String) {
        let mut out = Vec::new();
        let mut err = Vec::new();
        let argv: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        let code = suspects_command(&argv, cwd, &ASCII_GLYPHS, &mut out, &mut err);
        (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
    }

    fn fixture() -> TestProject {
        let nodes = [
            node("caller", NodeKind::Function, "src/a.ts", Language::Typescript),
            node("target", NodeKind::Function, "src/b.ts", Language::Typescript),
            node("target2", NodeKind::Function, "src/c.ts", Language::Typescript),
        ];
        let edges = ["target", "target2"].map(|target| Edge {
            source: "caller".into(), target: target.into(), kind: EdgeKind::Calls,
            metadata: Some(serde_json::json!({"resolvedBy": "fuzzy", "confidence": 0.5, "refName": target}).as_object().unwrap().clone()),
            line: Some(7), column: None, provenance: None,
        });
        TestProject::with_rows("cli-suspects-edges", &nodes, &edges, &[], false)
    }

    #[test]
    fn zit_text_report_matches_handler_cli_defaults() {
        let p = fixture();
        let args = serde_json::json!({"limit": 50, "maxEdgesPerTarget": 5, "format": "text"});
        let result = handle_suspects(&p.open(), args.as_object().unwrap(), None);
        assert!(!result.is_error);
        assert!(result.content[0].text.starts_with("2 suspect targets (2 call edges)"));
        assert_eq!(run(&[], p.root()), (0, format!("{}\n", result.content[0].text), String::new()));
    }

    #[test]
    fn zit_json_limit_one_and_zero_edges() {
        let p = fixture();
        let (code, out, err) = run(&["--json", "-l", "1", "-e", "0"], p.root());
        assert_eq!((code, err.as_str()), (0, ""));
        let json: serde_json::Value = serde_json::from_str(&out).unwrap();
        let suspects = json["suspects"].as_array().unwrap();
        assert_eq!(suspects.len(), 1);
        assert_eq!(suspects[0]["edges"], serde_json::json!([]));
        assert!(suspects[0]["edgeCount"].as_u64().unwrap() > 0);
    }

    #[test]
    fn zit_all_limit_lists_every_target() {
        let p = fixture();
        let (code, out, err) = run(&["--json", "-l", "all"], p.root());
        assert_eq!((code, err.as_str()), (0, ""));
        let json: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!(json["suspects"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn zit_cli_and_mcp_agree_on_first_target() {
        let p = fixture();
        let (code, out, err) = run(&["--json", "-l", "1"], p.root());
        assert_eq!((code, err.as_str()), (0, ""));
        let cli: serde_json::Value = serde_json::from_str(&out).unwrap();
        let args = serde_json::json!({"format": "json", "limit": 1});
        let result = handle_suspects(&p.open(), args.as_object().unwrap(), None);
        assert!(!result.is_error);
        let mcp: serde_json::Value = serde_json::from_str(&result.content[0].text).unwrap();
        assert!(cli["suspects"][0]["targetId"].is_string());
        assert_eq!(cli["suspects"][0]["targetId"], mcp["suspects"][0]["targetId"]);
    }

    #[test]
    fn zit_empty_index_prints_text_report() {
        let p = TestProject::with_rows("cli-suspects-empty", &[], &[], &[], false);
        assert_eq!(run(&[], p.root()), (0, "No suspect call edges.\n".into(), String::new()));
    }

    #[test]
    fn zit_empty_index_prints_json_report() {
        let p = TestProject::with_rows("cli-suspects-json", &[], &[], &[], false);
        assert_eq!(run(&["--json"], p.root()), (0, "{\n  \"version\": 1,\n  \"suspects\": []\n}\n".into(), String::new()));
    }

    #[test]
    fn zit_subdirectory_resolves_to_parent_index() {
        let p = TestProject::with_rows("cli-suspects-sub", &[], &[], &[], false);
        std::fs::create_dir(p.root().join("src")).unwrap();
        assert_eq!(run(&[], &p.root().join("src")), (0, "No suspect call edges.\n".into(), String::new()));
    }

    #[test]
    fn zit_no_index_reports_resolved_start() {
        let p = TempDir::new("suspects-unindexed");
        assert_eq!(run(&["-p", p.path.to_str().unwrap()], &p.path), (1, String::new(), format!("✗ No CodeGraph index at or above {}. Run `tessera init` in the project first.\n", p.path.display())));
    }

    #[test]
    fn zit_invalid_limit_is_reported_before_root_lookup() {
        let p = TempDir::new("suspects-limit");
        for value in ["0", "x"] {
            assert_eq!(run(&["-l", value], &p.path), (1, String::new(), format!("✗ --limit must be a positive integer or \"all\", got \"{value}\".\n")));
        }
    }

    #[test]
    fn zit_invalid_edges_is_reported_before_root_lookup() {
        let p = TempDir::new("suspects-edges");
        for value in ["-1", "x"] {
            assert_eq!(run(&["-e", value], &p.path), (1, String::new(), format!("✗ --edges must be a non-negative integer, got \"{value}\".\n")));
        }
    }

    #[test]
    fn zit_limit_is_validated_before_edges() {
        let p = TempDir::new("suspects-order");
        assert_eq!(run(&["-l", "0", "-e", "x"], &p.path), (1, String::new(), "✗ --limit must be a positive integer or \"all\", got \"0\".\n".into()));
    }

    #[test]
    fn zit_positional_arguments_are_rejected() {
        let p = TempDir::new("suspects-positional");
        assert_eq!(run(&["unexpected"], &p.path), (1, String::new(), "error: too many arguments for 'suspects'. Expected 0 arguments but got 1.\n".into()));
    }

    #[test]
    fn zit_unknown_option_is_rejected() {
        let p = TempDir::new("suspects-unknown");
        assert_eq!(run(&["--bogus"], &p.path), (1, String::new(), "error: unknown option '--bogus'\n".into()));
    }
}
