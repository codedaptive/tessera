//! The callers command read in one state of the index: the fork's text, or the not-found line, then
//! one blank line, the completeness line and the `Index:` lines (SPEC-codegraph-server rules 45, 53
//! and 54); `--json` is the fork's object with `completeness` and `indexState` last. The not-found
//! object under `--json` is `zit_cli_callers_missing_symbol_is_json`'s (crates/tessera/tests/cli).

use super::callers_answer;
use crate::nav_commands::support::NavArgs;
use ::cli_support::UNICODE_GLYPHS as G;
use ::shared::{Edge, Node};
use ::tool_support::project::test_project::TestProject;
use serde_json::{json, Value};
use std::path::Path;

/// `parseToken` (lex.ts) called by `caller` (main.ts).
fn project() -> TestProject {
    let node = |id: &str, name: &str, path: &str| -> Node {
        serde_json::from_value(json!({
            "id": id, "kind": "function", "name": name, "qualifiedName": name, "filePath": path,
            "language": "typescript", "startLine": 1, "endLine": 2, "startColumn": 0, "endColumn": 0, "updatedAt": 0,
        }))
        .unwrap()
    };
    let edge: Edge = serde_json::from_value(json!({"source": "c", "target": "p", "kind": "calls"})).unwrap();
    let nodes = [node("p", "parseToken", "lex.ts"), node("c", "caller", "main.ts")];
    TestProject::with_rows("nav-callers-answer", &nodes, &[edge], &[], true)
}

fn run(project: &TestProject, symbol: &str, options: &[(&str, &str)]) -> String {
    let opened = project.open();
    let args = NavArgs {
        options: options.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(),
        positionals: vec![symbol.to_string()],
    };
    let mut out = Vec::new();
    assert_eq!(callers_answer(&opened, project.root(), &args, &G, &mut out), Ok(0));
    opened.close().unwrap();
    String::from_utf8(out).unwrap()
}

mod integration {
    use super::*;

    #[test]
    fn zit_callers_answer() {
        let p = project();
        let unfinished = "the index's last build or sync did not finish";
        let index = "Index: no revision write 0\n";
        let rows = [
            (
                "found",
                "parseToken",
                vec![],
                format!(
                    "\nCallers of \"parseToken\" (1):\n\nfunction parseToken (typescript) — lex.ts:1\n\
                     function    caller\n  main.ts:1\n\nMay be missing edges: {unfinished}\n{index}"
                ),
            ),
            (
                "cut by the limit",
                "parseToken",
                vec![("--limit", "0")],
                format!(
                    "\nCallers of \"parseToken\" (0 of 1):\n\nfunction parseToken (typescript) — lex.ts:1\n\
                     Showing 0 of 1; pass --limit to widen.\n\n\
                     May be missing edges: cut short by the limit of 0; {unfinished}\n{index}"
                ),
            ),
            ("not found", "zzzq", vec![], format!("{} Symbol \"zzzq\" not found\n\nMay be missing edges: {unfinished}\n{index}", G.info)),
        ];
        for (case, symbol, options, expected) in rows {
            assert_eq!(run(&p, symbol, &options), expected, "{case}");
        }
        let value: Value = serde_json::from_str(&run(&p, "parseToken", &[("--json", "true")])).unwrap();
        let keys: Vec<&str> = value.as_object().unwrap().keys().map(String::as_str).collect();
        assert_eq!(
            keys,
            ["symbol", "targets", "ambiguous", "aggregation", "filteredOut", "definitions", "callers", "total", "limit", "truncated", "completeness", "indexState"]
        );
        let incomplete =
            json!({"complete": false, "reasons": [{"kind": "incomplete-index", "detail": unfinished}]});
        assert_eq!(value["completeness"], incomplete);
        let layer = &value["indexState"][0];
        assert_eq!((&layer["revision"], &layer["writes"]), (&Value::Null, &json!(0)));
        assert!(Path::new(layer["folder"].as_str().unwrap()).ends_with(p.root().file_name().unwrap()), "{layer}");
    }
}
