//! `answer_implementations` on a real store (fork 4fdda779 src/bin/codegraph.ts:2923-2998): the not-found answer
//! with the top search names (2925-2928), the not-a-type sentence (2929-2933), the `--file` miss note (2936-2939),
//! and the JSON (2968-2983) and text (2984-2998) answers for an interface with one implementor.

use super::answer_implementations;
use crate::nav_commands::support::NavArgs;
use ::cli_support::UNICODE_GLYPHS as G;
use ::shared::{Edge, Node};
use ::tool_support::project::test_project::TestProject;
use serde_json::json;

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
    let nodes = [
        node("shape", "interface", "Shape", "shapes.ts", 1),
        node("square", "class", "Square", "shapes.ts", 2),
        node("measure", "function", "measure", "shapes.ts", 4),
        node("other-shape", "interface", "Shape", "other.ts", 1),
    ];
    let edges: Vec<Edge> =
        vec![serde_json::from_value(json!({"source": "square", "target": "shape", "kind": "implements"})).unwrap()];
    TestProject::with_rows("nav-implementations-answer", &nodes, &edges, &[], true)
}

fn run(symbol: &str, options: &[(&str, &str)]) -> (i32, String) {
    let p = project();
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

mod integration {
    use super::*;

    #[test]
    fn rit_an_unknown_symbol_is_an_info_answer_with_the_searchs_names() {
        assert_eq!(
            run("Squar", &[]),
            (0, format!("{} Symbol \"Squar\" not found — did you mean: Square?\n", G.info))
        );
    }

    #[test]
    fn rit_a_symbol_that_is_not_a_type_says_so() {
        assert_eq!(
            run("measure", &[]),
            (0, format!(
                "{} \"measure\" is function measure (typescript) — shapes.ts:4 — not a type something can implement or extend.\n",
                G.info
            ))
        );
    }

    #[test]
    fn rit_a_file_no_definition_matches_prints_the_note_and_every_definition() {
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
    fn rit_the_text_answer_lists_the_implementor() {
        assert_eq!(
            run("Shape", &[("--file", "shapes.ts")]),
            (0, "\nImplementations of interface Shape (typescript) — shapes.ts:1 — 1 direct:\n\n  class     Square  implements  shapes.ts:2\n\n".to_string())
        );
    }

    #[test]
    fn rit_the_json_answer_has_the_forks_shape() {
        let (status, text) = run("Shape", &[("--file", "shapes.ts"), ("--json", "true")]);
        assert_eq!(status, 0);
        assert_eq!(text, r#"{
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
  ]
}
"#);
    }
}
