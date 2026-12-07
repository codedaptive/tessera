//! `answer_implementations` on a real store (fork 4fdda779 src/bin/codegraph.ts:2923-2998), read
//! in one state of the index and naming it (SPEC-codegraph-server rules 53 and 54): the not-found
//! answer with the top search names (2925-2928) and the not-a-type sentence (2929-2933), each
//! followed by a blank line and the `Index:` line of the state read, or under `--json` one object
//! of `message` and `indexState`; the `--file` miss note (2936-2939); the JSON (2968-2983) and
//! text (2984-2998) answers for an interface with one implementor, ending with `indexState` or the
//! `Index:` line; and a shown file that differs on disk, named by `Stale:` or `staleFiles`.

use super::answer_implementations;
use crate::nav_commands::support::NavArgs;
use ::cli_support::UNICODE_GLYPHS as G;
use ::shared::{Edge, FileRecord, Language, Node};
use ::tool_support::project::test_project::{file_record, TestProject};
use serde_json::{json, Value};
use std::path::Path;

fn node(id: &str, kind: &str, name: &str, path: &str, line: u32) -> Node {
    serde_json::from_value(json!({
        "id": id, "kind": kind, "name": name, "qualifiedName": name, "filePath": path,
        "language": "typescript", "startLine": line, "endLine": line, "startColumn": 0, "endColumn": 0, "updatedAt": 0,
    }))
    .unwrap()
}

/// `interface Shape` (shapes.ts:1), `class Square implements Shape` (shapes.ts:2), `function measure`
/// (shapes.ts:4), and a second `interface Shape` (other.ts:1) with no implementor.
fn project() -> TestProject {
    project_with("nav-implementations-answer", &[])
}

fn project_with(label: &str, files: &[FileRecord]) -> TestProject {
    let nodes = [
        node("shape", "interface", "Shape", "shapes.ts", 1),
        node("square", "class", "Square", "shapes.ts", 2),
        node("measure", "function", "measure", "shapes.ts", 4),
        node("other-shape", "interface", "Shape", "other.ts", 1),
    ];
    let edges: Vec<Edge> =
        vec![serde_json::from_value(json!({"source": "square", "target": "shape", "kind": "implements"})).unwrap()];
    TestProject::with_rows(label, &nodes, &edges, files, true)
}

fn run(symbol: &str, options: &[(&str, &str)]) -> (i32, String) {
    run_on(&project(), symbol, options)
}

fn run_on(p: &TestProject, symbol: &str, options: &[(&str, &str)]) -> (i32, String) {
    let project = p.open();
    let args = NavArgs {
        options: options.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(),
        positionals: vec![symbol.to_string()],
    };
    let mut out = Vec::new();
    let status = answer_implementations(&project, p.root(), &args, &G, &mut out).unwrap();
    project.close().unwrap();
    (status, String::from_utf8(out).unwrap())
}

/// `text`, a JSON answer read from one layer, with that layer's folder, which must be the project
/// `root`, written `<root>`.
fn masked(text: &str, root: &Path) -> String {
    let value: Value = serde_json::from_str(text).unwrap_or_else(|e| panic!("{e}: {text}"));
    let folder = value["indexState"][0]["folder"].as_str().unwrap_or_else(|| panic!("{text}"));
    assert!(Path::new(folder).ends_with(root.file_name().unwrap()), "{folder}");
    text.replace(folder, "<root>")
}

mod integration {
    use super::*;

    /// The fixture's index is written by the store's writer: no build or sync finished.
    const INDEX: &str = "\n\nIndex: no revision write 0\n";

    /// The guidance object `--json` answers in place of entries, `message` written as in JSON.
    fn guidance(message: &str) -> String {
        format!(
            "{{\n  \"message\": \"{}\",\n  \"indexState\": [\n    {{\n      \
             \"folder\": \"<root>\",\n      \"revision\": null,\n      \"writes\": 0\n    \
             }}\n  ]\n}}\n",
            message.replace('"', "\\\"")
        )
    }

    #[test]
    fn zit_an_unknown_symbol_is_an_info_answer_with_the_searchs_names() {
        let p = project();
        let line = format!("{} Symbol \"Squar\" not found — did you mean: Square?", G.info);
        assert_eq!(run_on(&p, "Squar", &[]), (0, format!("{line}{INDEX}")));
        let (status, text) = run_on(&p, "Squar", &[("--json", "true")]);
        assert_eq!((status, masked(&text, p.root())), (0, guidance(&line)));
    }

    #[test]
    fn zit_a_symbol_that_is_not_a_type_says_so() {
        let p = project();
        let line = format!(
            "{} \"measure\" is function measure (typescript) — shapes.ts:4 — not a type something \
             can implement or extend.",
            G.info
        );
        assert_eq!(run_on(&p, "measure", &[]), (0, format!("{line}{INDEX}")));
        let (status, text) = run_on(&p, "measure", &[("--json", "true")]);
        assert_eq!((status, masked(&text, p.root())), (0, guidance(&line)));
    }

    #[test]
    fn zit_a_file_no_definition_matches_prints_the_note_and_every_definition() {
        let (status, text) = run("Shape", &[("--file", "nope.ts")]);
        assert_eq!(status, 0);
        assert!(text.starts_with(&format!(
            "{} no definition of \"Shape\" matches file \"nope.ts\" — showing all definitions instead.\n",
            G.warn
        )), "{text}");
        assert!(text.contains(
            "\nImplementations of interface Shape (typescript) — shapes.ts:1 — 1 direct:\n\n  class     Square  implements  shapes.ts:2\n\n"
        ), "{text}");
        assert!(text.contains(
            "\nImplementations of interface Shape (typescript) — other.ts:1 — 0 direct:\n\n  (none in the index)\n\n"
        ), "{text}");
    }

    #[test]
    fn zit_the_text_answer_lists_the_implementor() {
        assert_eq!(
            run("Shape", &[("--file", "shapes.ts")]),
            (
                0,
                format!(
                    "\nImplementations of interface Shape (typescript) — shapes.ts:1 — 1 direct:\n\
                     \n  class     Square  implements  shapes.ts:2{INDEX}"
                )
            )
        );
    }

    #[test]
    fn zit_the_json_answer_has_the_forks_shape() {
        let p = project();
        let (status, text) = run_on(&p, "Shape", &[("--file", "shapes.ts"), ("--json", "true")]);
        assert_eq!(status, 0);
        assert_eq!(masked(&text, p.root()), r#"{
  "symbol": "Shape",
  "depth": 1,
  "targets": [
    {
      "name": "Shape",
      "kind": "interface",
      "filePath": "shapes.ts",
      "startLine": 1,
      "id": "shape",
      "qualifiedName": "Shape",
      "language": "typescript"
    }
  ],
  "ambiguous": false,
  "file": "shapes.ts",
  "filteredOut": false,
  "definitions": [
    {
      "definition": {
        "name": "Shape",
        "kind": "interface",
        "filePath": "shapes.ts",
        "startLine": 1,
        "id": "shape",
        "qualifiedName": "Shape",
        "language": "typescript"
      },
      "roots": [
        "shape"
      ],
      "directSubtypes": 1,
      "bounded": false,
      "implementations": [
        {
          "name": "Square",
          "kind": "class",
          "filePath": "shapes.ts",
          "startLine": 2,
          "qualifiedName": "Square",
          "language": "typescript",
          "relation": "implements",
          "depth": 1,
          "test": false,
          "synthesized": false
        }
      ]
    }
  ],
  "indexState": [
    {
      "folder": "<root>",
      "revision": null,
      "writes": 0
    }
  ]
}
"#);
    }

    #[test]
    fn zit_a_shown_file_that_differs_on_disk_is_named_stale() {
        let records = [file_record("shapes.ts", Language::Typescript, 3)];
        let p = project_with("nav-implementations-stale", &records);
        std::fs::write(p.root().join("shapes.ts"), "interface Shape {}\n").unwrap();
        let (status, text) = run_on(&p, "Shape", &[("--file", "shapes.ts")]);
        assert_eq!(status, 0);
        let end = "shapes.ts:2\n\nStale: shapes.ts\nIndex: no revision write 0\n";
        assert!(text.ends_with(end), "{text}");
        let (status, text) = run_on(&p, "Shape", &[("--file", "shapes.ts"), ("--json", "true")]);
        assert_eq!(status, 0);
        let value: Value = serde_json::from_str(&text).unwrap();
        let keys: Vec<&str> = value.as_object().unwrap().keys().map(String::as_str).collect();
        assert_eq!(keys.last().copied(), Some("staleFiles"), "{text}");
        assert_eq!(value["staleFiles"], json!(["shapes.ts"]), "{text}");
    }
}
