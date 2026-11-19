//! `exported_by_name`: exported declarations, then local export clauses and CommonJS assignments.

use super::exported_by_name::exported_by_name;
use super::test_fixture::{decl, project, python_decl};
use ::shared::NodeKind;

#[test]
fn zut_python_docstring_export_clause_aliases_as_the_fork_reads_it() {
    let ctx = project(
        &[("mod.py", "\"\"\"\nexport { real as phantom };\n\"\"\"\n\n\ndef real():\n    return 1\n")],
        vec![python_decl(NodeKind::Function, "real", "mod.py", 6, "real")],
    );
    assert_eq!(exported_by_name("mod.py", "phantom", &ctx).map(|n| n.id), Some("real@mod.py:6".into()));
}

#[test]
#[ignore = "fork-faithful, disputed (Kong agent-ada29ce4be6758aac#7): fork 4fdda779 import-resolver.ts:377-395 and alias-binding.ts:115 gives real (fixture case9); correct answer pinned under R-5 + S-7 item 3"]
fn zut_correct_python_docstring_export_clause_binds_nothing() {
    let ctx = project(
        &[("mod.py", "\"\"\"\nexport { real as phantom };\n\"\"\"\n\n\ndef real():\n    return 1\n")],
        vec![python_decl(NodeKind::Function, "real", "mod.py", 6, "real")],
    );
    assert_eq!(exported_by_name("mod.py", "phantom", &ctx), None);
}

#[test]
fn an_exported_declaration_is_found_by_name_and_an_unexported_one_is_not() {
    let nodes = vec![
        decl(NodeKind::Function, "shown", "a.ts", 1, true),
        decl(NodeKind::Function, "hidden", "a.ts", 2, false),
    ];
    let ctx = project(
        &[("a.ts", "export function shown() {}\nfunction hidden() {}\n")],
        nodes,
    );
    assert_eq!(
        exported_by_name("a.ts", "shown", &ctx).map(|n| n.name),
        Some("shown".into())
    );
    assert_eq!(exported_by_name("a.ts", "hidden", &ctx), None);
}

#[test]
fn a_local_export_clause_binds_a_renamed_name_to_its_declaration() {
    let nodes = vec![decl(NodeKind::Function, "realImpl", "a.ts", 1, false)];
    let ctx = project(
        &[(
            "a.ts",
            "function realImpl() {}\nexport { realImpl as alias };\n",
        )],
        nodes,
    );
    assert_eq!(
        exported_by_name("a.ts", "alias", &ctx).map(|n| n.name),
        Some("realImpl".into())
    );
}

#[test]
fn a_commonjs_assignment_binds_its_name() {
    let nodes = vec![decl(NodeKind::Function, "setCharset", "a.js", 1, false)];
    let ctx = project(
        &[(
            "a.js",
            "function setCharset() {}\nexports.charset = setCharset;\n",
        )],
        nodes,
    );
    assert_eq!(
        exported_by_name("a.js", "charset", &ctx).map(|n| n.name),
        Some("setCharset".into())
    );
}

#[test]
fn an_alias_whose_declaration_is_missing_binds_nothing() {
    let ctx = project(&[("a.ts", "export { ghost as spirit };\n")], vec![]);
    assert_eq!(exported_by_name("a.ts", "spirit", &ctx), None);
}
