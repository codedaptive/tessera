//! Python module-level exports.

use super::exported_nodes::exported_nodes;
use super::test_fixture::{decl, project, python_decl};
use ::shared::NodeKind;

#[test]
fn zut_python_chase_exported_nodes_include_only_top_level_declarations() {
    let ctx = project(
        &[("pkg/mod.py", ""), ("pkg/mod.ts", "")],
        vec![
            python_decl(NodeKind::Function, "f", "pkg/mod.py", 1, "f"),
            python_decl(NodeKind::Class, "C", "pkg/mod.py", 2, "C"),
            python_decl(NodeKind::Variable, "v", "pkg/mod.py", 3, "v"),
            python_decl(NodeKind::Constant, "K", "pkg/mod.py", 4, "K"),
            python_decl(NodeKind::Function, "inner", "pkg/mod.py", 5, "outer::inner"),
            python_decl(NodeKind::Method, "m", "pkg/mod.py", 6, "C::m"),
            decl(NodeKind::Function, "unflagged", "pkg/mod.ts", 1, false),
            decl(NodeKind::Function, "flagged", "pkg/mod.ts", 2, true),
        ],
    );
    let names: Vec<_> = exported_nodes("pkg/mod.py", &ctx)
        .into_iter()
        .map(|n| n.name)
        .collect();
    assert_eq!(names, ["f", "C", "v", "K"]);
    let names: Vec<_> = exported_nodes("pkg/mod.ts", &ctx)
        .into_iter()
        .map(|n| n.name)
        .collect();
    assert_eq!(names, ["flagged"]);
}
