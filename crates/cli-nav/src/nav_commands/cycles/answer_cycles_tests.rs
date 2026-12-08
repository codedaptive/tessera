//! The cycles answer over an opened index: report, its index state and status, read through the real store
//! (SPEC-codegraph-server rules 53 and 54).

use super::answer_cycles;

mod integration {
    use super::*;
    use super::super::super::support::NavArgs;
    use ::cli_support::UNICODE_GLYPHS;
    use ::shared::{Edge, Language, NodeKind};
    use ::tool_support::project::test_project::{file_record, node, TestProject};
    use serde_json::json;

    /// `src/a.ts` and `src/b.ts`, with import edges both ways when `cycle`; only `src/a.ts` has a file record,
    /// and its file on disk differs from it.
    fn project(label: &str, cycle: bool) -> TestProject {
        let ts = Language::Typescript;
        let nodes = [node("a", NodeKind::File, "src/a.ts", ts), node("b", NodeKind::File, "src/b.ts", ts)];
        let edge = |source: &str, target: &str| -> Edge {
            serde_json::from_value(json!({"source": source, "target": target, "kind": "imports"})).unwrap()
        };
        let edges = if cycle { vec![edge("a", "b"), edge("b", "a")] } else { Vec::new() };
        let p = TestProject::with_rows(label, &nodes, &edges, &[file_record("src/a.ts", ts, 1)], false);
        std::fs::create_dir(p.root().join("src")).unwrap();
        std::fs::write(p.root().join("src/a.ts"), "import './b';\n").unwrap();
        p
    }

    fn answer(p: &TestProject, json: bool) -> (Result<i32, String>, String) {
        let opened = p.open();
        let mut options = NavArgs::default();
        if json {
            options.options.insert("--json".to_string(), "true".to_string());
        }
        let mut out = Vec::new();
        let status = answer_cycles(&opened, &options, &UNICODE_GLYPHS, &mut out);
        opened.close().unwrap();
        (status, String::from_utf8(out).unwrap())
    }

    #[test]
    fn rit_answer_cycles() {
        // fork 4fdda779 src/bin/codegraph.ts:3176-3192: the report, exit 1 with cycles and 0 without; rule 53's
        // state of a test store (no revision, write 0), and the named file that differs on disk.
        let none = project("cycles-answer-none", false);
        let cycle = project("cycles-answer-cycle", true);
        let state = |p: &TestProject| {
            format!("\"indexState\": [\n    {{\n      \"folder\": {},\n      \"revision\": null,\n      \"writes\": 0\n    }}\n  ]",
                json!(p.root().to_string_lossy()))
        };
        let rows: Vec<(&str, &TestProject, bool, i32, String)> = vec![
            ("text none", &none, false, 0, "✓ No circular imports found\n\nIndex: no revision write 0\n".into()),
            ("json none", &none, true, 0, format!("{{\n  \"count\": 0,\n  \"cycles\": [],\n  {}\n}}\n", state(&none))),
            ("text cycle", &cycle, false, 1,
                "\nCircular imports: 1 group, 2 files\n\n1. 2 files\n   src/a.ts\n   src/b.ts\n\nStale: src/a.ts\nIndex: no revision write 0\n".into()),
            ("json cycle", &cycle, true, 1, format!(
                "{{\n  \"count\": 1,\n  \"cycles\": [\n    [\n      \"src/a.ts\",\n      \"src/b.ts\"\n    ]\n  ],\n  {},\n  \"staleFiles\": [\n    \"src/a.ts\"\n  ]\n}}\n",
                state(&cycle))),
        ];
        for (name, p, json, status, expected) in rows {
            assert_eq!(answer(p, json), (Ok(status), expected), "{name}");
        }
    }
}
