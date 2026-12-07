//! The callees command read in one state of the index: the fork's text, or the not-found line, then
//! one blank line and the `Index:` lines with no completeness line, as `codegraph_callees` ends
//! (SPEC-codegraph-server rules 53 and 54); `--json` is the fork's object with `indexState` last,
//! or for a symbol not found one object of `message` and `indexState`.

use super::callees_answer;
use crate::nav_commands::support::NavArgs;
use ::cli_support::UNICODE_GLYPHS as G;
use ::shared::{Edge, Node};
use ::tool_nav::handlers::callees::handle_callees;
use ::tool_support::project::test_project::TestProject;
use serde_json::{json, Map, Value};

/// `caller` (main.ts) calls `parseToken` (lex.ts).
fn project() -> TestProject {
    let node = |id: &str, name: &str, path: &str| -> Node {
        serde_json::from_value(json!({
            "id": id, "kind": "function", "name": name, "qualifiedName": name, "filePath": path,
            "language": "typescript", "startLine": 1, "endLine": 2, "startColumn": 0,
            "endColumn": 0, "updatedAt": 0,
        }))
        .unwrap()
    };
    let edge: Edge =
        serde_json::from_value(json!({"source": "c", "target": "p", "kind": "calls"})).unwrap();
    let nodes = [node("p", "parseToken", "lex.ts"), node("c", "caller", "main.ts")];
    TestProject::with_rows("nav-callees-answer", &nodes, &[edge], &[], true)
}

fn run(project: &TestProject, symbol: &str, options: &[(&str, &str)]) -> String {
    let opened = project.open();
    let args = NavArgs {
        options: options.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(),
        positionals: vec![symbol.to_string()],
    };
    let mut out = Vec::new();
    assert_eq!(callees_answer(&opened, project.root(), &args, &G, &mut out), Ok(0));
    opened.close().unwrap();
    String::from_utf8(out).unwrap()
}

/// The keys of a JSON object answer, in order.
fn keys(text: &str) -> (Value, Vec<String>) {
    let value: Value = serde_json::from_str(text).unwrap_or_else(|e| panic!("{e}: {text}"));
    let keys = value.as_object().unwrap().keys().cloned().collect();
    (value, keys)
}

mod integration {
    use super::*;

    #[test]
    fn zit_callees_answer() {
        let p = project();
        let index = "Index: no revision write 0\n";
        let rows = [
            (
                "found",
                "caller",
                format!(
                    "\nCallees of \"caller\" (1):\n\nfunction caller (typescript) — main.ts:1\n\
                     function    parseToken\n  lex.ts:1\n\n{index}"
                ),
            ),
            ("not found", "zzzq", format!("{} Symbol \"zzzq\" not found\n\n{index}", G.info)),
            (
                "not found, near",
                "parseTok",
                format!(
                    "{} Symbol \"parseTok\" not found — did you mean: parseToken?\n\n{index}",
                    G.info
                ),
            ),
        ];
        for (case, symbol, expected) in rows {
            assert_eq!(run(&p, symbol, &[]), expected, "{case}");
        }
        let json = [("--json", "true")];
        let (found, found_keys) = keys(&run(&p, "caller", &json));
        assert_eq!(found_keys.last().map(String::as_str), Some("indexState"), "{found}");
        assert!(found.get("completeness").is_none() && found.get("staleFiles").is_none(), "{found}");
        assert_eq!(found["callees"][0]["name"], "parseToken", "{found}");
        let (missing, missing_keys) = keys(&run(&p, "zzzq", &json));
        assert_eq!(missing_keys, ["message", "indexState"], "{missing}");
        assert_eq!(missing["message"], json!(format!("{} Symbol \"zzzq\" not found", G.info)));
        for (case, answer) in [("found", &found), ("not found", &missing)] {
            let layer = &answer["indexState"][0];
            assert_eq!((&layer["revision"], &layer["writes"]), (&Value::Null, &json!(0)), "{case}");
        }
    }

    #[test]
    fn zit_callees_answer_ends_as_the_tool_does() {
        let p = project();
        let opened = p.open();
        for symbol in ["caller", "zzzq"] {
            let args = Map::from_iter([("symbol".to_string(), json!(symbol))]);
            let tool = handle_callees(&opened, &args, None).content[0].text.clone();
            let cli = run(&p, symbol, &[]);
            // The tool's text has no newline after its last line; the CLI's ends with one.
            let tool_end = format!("{tool}\n").rsplit_once("\n\n").map(|(_, end)| end.to_string());
            let cli_end = cli.rsplit_once("\n\n").map(|(_, end)| end.to_string());
            assert_eq!(cli_end, tool_end, "{symbol}: {cli:?} against {tool:?}");
        }
        opened.close().unwrap();
    }
}
