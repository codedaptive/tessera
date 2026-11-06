//! `esm_default_export`, `unstated_default_guess` and `has_esm_default_export`.

use super::esm_default_export::esm_default_export;
use super::has_esm_default_export::has_esm_default_export;
use super::test_fixture::{decl, project};
use super::unstated_default_guess::unstated_default_guess;
use crate::shared::NodeKind;

fn name(n: Option<crate::shared::Node>) -> Option<String> {
    n.map(|n| n.name)
}

#[test]
fn the_statement_beats_the_guess_and_an_anonymous_default_is_nothing() {
    let nodes = vec![
        decl(NodeKind::Function, "first", "a.ts", 1, true),
        decl(NodeKind::Function, "Page", "a.ts", 3, true),
    ];
    let ctx = project(
        &[(
            "a.ts",
            "export function first() {}\n\nexport default function Page() {}\n",
        )],
        nodes.clone(),
    );
    assert_eq!(
        name(esm_default_export("a.ts", &ctx)).as_deref(),
        Some("Page")
    );
    let ctx = project(
        &[(
            "a.ts",
            "export function first() {}\nexport default () => 1;\n",
        )],
        nodes,
    );
    assert_eq!(esm_default_export("a.ts", &ctx), None);
}

#[test]
fn an_unnamed_default_falls_back_to_the_component_then_the_first_function_or_class() {
    let nodes = vec![
        decl(NodeKind::Function, "fn", "a.ts", 1, true),
        decl(NodeKind::Class, "Cls", "a.ts", 2, true),
        decl(NodeKind::Component, "Comp", "a.ts", 3, true),
        decl(NodeKind::Function, "hidden", "a.ts", 4, false),
    ];
    let ctx = project(&[("a.ts", "export default memo(x);\n")], nodes.clone());
    assert_eq!(
        name(unstated_default_guess("a.ts", &ctx)).as_deref(),
        Some("Comp")
    );
    assert_eq!(
        name(esm_default_export("a.ts", &ctx)).as_deref(),
        Some("Comp")
    );
    let without_component: Vec<_> = nodes
        .into_iter()
        .filter(|n| n.kind != NodeKind::Component)
        .collect();
    let ctx = project(&[("a.ts", "export default memo(x);\n")], without_component);
    assert_eq!(
        name(unstated_default_guess("a.ts", &ctx)).as_deref(),
        Some("fn")
    );
}

#[test]
fn a_module_has_a_default_when_it_is_a_component_or_has_the_statement() {
    let ctx = project(
        &[
            ("a.ts", "export default 1;\n"),
            ("b.ts", "exports.f = 1;\n"),
            ("c.svelte", ""),
        ],
        vec![decl(NodeKind::Component, "C", "c.svelte", 1, true)],
    );
    assert!(has_esm_default_export("a.ts", &ctx));
    assert!(!has_esm_default_export("b.ts", &ctx));
    assert!(has_esm_default_export("c.svelte", &ctx));
}

#[test]
fn a_default_inside_a_string_or_a_non_script_file_is_not_a_statement() {
    let ctx = project(
        &[
            ("a.ts", "const s = ' export default';\n"),
            ("a.json", "export default x\n"),
        ],
        vec![],
    );
    assert!(!has_esm_default_export("a.ts", &ctx));
    assert!(!has_esm_default_export("a.json", &ctx));
}
