//! CommonJS forwarding and export-clause bindings, following import-resolver.ts:377-395 and
//! 4316-4345 at fork 4fdda779.

use ::resolve::driver::ReferenceResolver;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::types::UnresolvedRef;
use ::shared::{EdgeKind, Language, NodeKind, ReferenceKind};

use crate::support::{node, Project};
use crate::support::e2e::Graph;

#[test]
fn zit_commonjs_name_wins_over_exported_neighbour() {
    let p = Project::new()
        // A hypothetical flagged neighbour: the fork's gap4 fixture does not flag exports.helper.
        .src("lib.js", "export function helper() {}\n")
        .src("lib.js", "exports.helper = function helper() {};\nfunction main() {}\nmodule.exports = main;\n")
        .src("use.mjs", "import main from './lib.js';\nmain();\n");
    assert_eq!(
        p.call_edges("use.mjs", "use.mjs", "main"),
        [(EdgeKind::Calls, "main@lib.js".to_string())]
    );
}

#[test]
fn zit_missing_commonjs_forward_has_no_call_edge() {
    // Pins the fork's absent fwd() edge, not the exported-neighbour selection branch.
    let p = Project::new()
        .src("fwd.js", "exports.guess = function guess() {};\nmodule.exports = require('./missing');\n")
        .src("use.mjs", "import fwd from './fwd.js';\nfwd();\n");
    assert_eq!(p.call_edges("use.mjs", "use.mjs", "fwd"), []);
}

#[test]
fn zit_namespace_member_reaches_forwarded_commonjs_module() {
    let p = Project::new()
        .src("nsfwd.js", "module.exports = require('./real');\n")
        .src("real.js", "function foo() {}\nmodule.exports = { foo };\n")
        .src("use.mjs", "import * as ns from './nsfwd.js';\nns.foo();\n");
    assert_eq!(
        p.call_edges("use.mjs", "use.mjs", "ns.foo"),
        [(EdgeKind::Calls, "foo@real.js".to_string())]
    );
}

#[test]
fn zit_export_alias_calls_module_function_not_method() {
    // The fork indexes Box::impl before the unqualified module binding impl.
    let mut ctx = MemoryContext::default();
    ctx.add_file("lib.js", "class Box {\n  impl() {}\n}\nfunction impl() {}\nexport { impl as alias, Box };\n");
    ctx.add_file("use.js", "import { alias } from './lib.js';\nalias();\n");
    ctx.add_node(node(NodeKind::File, "lib.js", "lib.js", "lib.js", 1, false));
    ctx.add_node(node(NodeKind::Class, "Box", "Box", "lib.js", 1, false));
    ctx.add_node(node(NodeKind::Method, "impl", "Box::impl", "lib.js", 2, false));
    ctx.add_node(node(NodeKind::Function, "impl", "impl", "lib.js", 4, false));
    let caller = node(NodeKind::File, "use.js", "use.js", "use.js", 1, false);
    ctx.add_node(caller.clone());
    let reference = UnresolvedRef {
        from_node_id: caller.id,
        reference_name: "alias".into(),
        reference_kind: ReferenceKind::Edge(EdgeKind::Calls),
        line: 2,
        column: 0,
        file_path: "use.js".into(),
        language: Language::Javascript,
        candidates: None,
        row_id: None,
        name_tail: None,
    };
    let imports = JsImportResolver::new();
    let resolved = ReferenceResolver::new(&ctx).with_imports(&imports).resolve_one(&reference);
    assert_eq!(resolved.map(|r| r.target_node_id), Some("function:lib.js:impl:4".to_string()));
}

// Return actual call edges from go at a line, retaining target kind, qualification and location.
fn go_calls_at(graph: &Graph, file: &str, line: u32) -> Vec<(NodeKind, String, String, u32)> {
    graph.all_edges().iter()
        .filter(|edge| edge.kind == EdgeKind::Calls && edge.line == Some(line))
        .filter(|edge| graph.nodes().iter().any(|n| n.id == edge.source && n.file_path == file && n.name == "go"))
        .map(|edge| {
            let target = graph.nodes().iter().find(|n| n.id == edge.target).expect("edge target");
            (target.kind, target.file_path.clone(), target.qualified_name.clone(), target.start_line)
        })
        .collect()
}

#[test]
fn zit_gap4_fork_fixture_call_edges() {
    let graph = Graph::index_with_imports(&[
        ("fwd.js", "exports.guess = function guess() {};\nmodule.exports = require(\"./missing\");\n"),
        ("lib.js", "exports.helper = function helper() {};\nfunction main() {}\nmodule.exports = main;\n"),
        ("nsfwd.js", "module.exports = require(\"./real\");\n"),
        ("real.js", "function foo() {}\nmodule.exports = { foo };\n"),
        ("use.mjs", "import main from \"./lib.js\";\nimport fwd from \"./fwd.js\";\nimport * as ns from \"./nsfwd.js\";\n\nexport function go() {\n  main();\n  fwd();\n  ns.foo();\n}\n"),
    ]);
    assert_eq!(go_calls_at(&graph, "use.mjs", 6), [(NodeKind::Function, "lib.js".into(), "main".into(), 2)]);
    assert_eq!(go_calls_at(&graph, "use.mjs", 7), []);
    assert_eq!(go_calls_at(&graph, "use.mjs", 8), [(NodeKind::Function, "real.js".into(), "foo".into(), 1)]);
}

#[test]
fn zit_gap5_fork_fixture_call_edge() {
    let graph = Graph::index_with_imports(&[
        ("lib.js", "class Box {\n  impl() {}\n}\nfunction impl() {}\nexport { impl as alias, Box };\n"),
        ("use.js", "import { alias } from \"./lib.js\";\n\nexport function go() {\n  alias();\n}\n"),
    ]);
    assert_eq!(go_calls_at(&graph, "use.js", 4), [(NodeKind::Function, "lib.js".into(), "impl".into(), 4)]);
}
