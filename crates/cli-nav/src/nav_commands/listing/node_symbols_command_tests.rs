//! `node --file <path> --symbols-only --json` and its `-j` form on a real index: the JSON symbols of an indexed file, a missing
//! file, and the text answer left as it was.

mod integration {
    use super::super::nav_command;
    use ::cli_support::UNICODE_GLYPHS;
    use ::index::{build_project_index, IndexOptions};
    use ::shared::test_support::TempDir;
    use ::store::location::database_path;
    use ::tool_node::handlers::node::handle_node_js_offset;
    use ::tool_support::project::IndexedProject;
    use serde_json::{json, Value};
    use std::path::Path;
    use std::time::Duration;

    fn indexed(label: &str, source: Option<&str>) -> TempDir {
        let dir = TempDir::new(label);
        if let Some(source) = source {
            std::fs::create_dir_all(dir.join("src")).unwrap();
            std::fs::write(dir.join("src/big.ts"), source).unwrap();
        }
        let db = database_path(&dir.path);
        std::fs::create_dir_all(db.parent().unwrap()).unwrap();
        let built = build_project_index(&dir.path, &db, &IndexOptions::default(), Duration::from_secs(30), &mut |_| {}, None).unwrap();
        assert!(built.success, "{built:?}");
        dir
    }

    fn node(dir: &TempDir, extra: &[&str]) -> (Option<i32>, String, String) {
        let mut args = vec!["-p", dir.path.to_str().unwrap()];
        args.extend_from_slice(extra);
        let args: Vec<String> = args.into_iter().map(str::to_owned).collect();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let status = nav_command("node", &args, Path::new("/"), &UNICODE_GLYPHS, &mut out, &mut err);
        (status, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
    }

    fn json_node(dir: &TempDir, args: &[&str]) -> Value {
        let (status, out, err) = node(dir, args);
        assert_eq!((status, err.as_str()), (Some(0), ""), "{out}");
        let object = out.strip_suffix('\n').expect("JSON must end in a newline");
        assert!(!object.ends_with('\n'));
        serde_json::from_str(object).unwrap()
    }

    #[test]
    fn zit_node_symbols_json_indexed_file() {
        let mut source = String::from("class Widget {\n  work() {\n    return 1;\n  }\n}\n");
        for n in 0..250 {
            source.push_str(&format!("function f{n}() {{\n  return {n};\n}}\n"));
        }
        let dir = indexed("node-symbols-large", Some(&source));
        let (_, text, _) = node(&dir, &["--file", "src/big.ts", "--symbols-only"]);
        assert!(text.contains("+52 more"), "{text}");
        for (flag, path, extra) in [
            ("--json", "./src/big.ts", vec!["--limit", "1", "--offset", "9"]),
            ("-j", "BIG.TS", vec![]),
        ] {
            let mut args = vec!["--file", path, "--symbols-only", flag];
            args.extend(extra);
            let result = json_node(&dir, &args);
            assert_eq!(result.as_object().unwrap().keys().map(String::as_str).collect::<Vec<_>>(), ["path", "indexed", "symbols"]);
            assert_eq!(result["path"], "src/big.ts");
            assert_eq!(result["indexed"], true);
            let symbols = result["symbols"].as_array().unwrap();
            assert_eq!(symbols.len(), 252);
            for symbol in symbols {
                assert_eq!(symbol.as_object().unwrap().keys().map(String::as_str).collect::<Vec<_>>(), ["name", "kind", "qualifiedName", "startLine", "endLine"]);
            }
            assert!(symbols.windows(2).all(|pair| pair[0]["startLine"].as_u64().unwrap() <= pair[1]["startLine"].as_u64().unwrap()));
            for (index, expected) in [
                (0, json!({"name":"Widget", "kind":"class", "qualifiedName":"Widget", "startLine":1, "endLine":5})),
                (1, json!({"name":"work", "kind":"method", "qualifiedName":"Widget::work", "startLine":2, "endLine":4})),
                (2, json!({"name":"f0", "kind":"function", "qualifiedName":"f0", "startLine":6, "endLine":8})),
                (251, json!({"name":"f249", "kind":"function", "qualifiedName":"f249", "startLine":753, "endLine":755})),
            ] {
                assert_eq!(symbols[index], expected);
            }
        }
    }

    #[test]
    fn zit_node_symbols_json_missing_file() {
        for dir in [indexed("node-symbols-missing", Some("function present() {}\n")), indexed("node-symbols-empty", None)] {
            assert_eq!(json_node(&dir, &["--file", "nope/missing.ts", "--symbols-only", "--json"]), json!({"path":"nope/missing.ts", "indexed":false, "symbols":[]}));
        }
    }

    #[test]
    fn zit_node_symbols_text_unchanged() {
        let dir = indexed("node-symbols-text", Some("function hello() {\n  return 1;\n}\n"));
        let project = IndexedProject::open(&dir.path).unwrap();
        let args = json!({"file":"src/big.ts", "symbolsOnly":true});
        let expected = handle_node_js_offset(&project, args.as_object().unwrap(), None, None);
        assert!(!expected.is_error);
        let (status, out, err) = node(&dir, &["--file", "src/big.ts", "--symbols-only"]);
        assert_eq!((status, err.as_str()), (Some(0), ""));
        assert_eq!(out, format!("{}\n", expected.content[0].text));
        assert!(out.contains("`hello` (function)"), "{out}");
        assert!(!out.contains('{'), "{out}");
        project.close().unwrap();
    }
}
