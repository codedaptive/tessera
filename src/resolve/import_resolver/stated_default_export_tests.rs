//! `stated_default_export`: what the file's own `export default` statement exports.

use super::stated_default::StatedDefault;
use super::stated_default_export::stated_default_export;
use super::test_fixture::{decl, project};
use crate::shared::NodeKind;

fn stated(src: &str, nodes: Vec<crate::shared::Node>) -> StatedDefault {
    let ctx = project(&[("a.ts", src)], nodes);
    stated_default_export("a.ts", &ctx)
}

#[test]
fn a_declaration_is_found_by_position_not_by_the_first_export() {
    // A page exports its loader above it; the statement's own function is the default.
    let src = "export function loader() {}\n\nexport default function Page() {}\n";
    let nodes = vec![
        decl(NodeKind::Function, "loader", "a.ts", 1, true),
        decl(NodeKind::Function, "Page", "a.ts", 3, true),
    ];
    assert!(matches!(stated(src, nodes), StatedDefault::Node(n) if n.name == "Page"));
}

#[test]
fn a_named_binding_is_found_exported_or_not() {
    let src = "const Home = () => 1;\nexport default Home;\n";
    let nodes = vec![decl(NodeKind::Function, "Home", "a.ts", 1, false)];
    assert!(matches!(stated(src, nodes), StatedDefault::Node(n) if n.name == "Home"));
}

#[test]
fn an_anonymous_function_class_or_arrow_is_anonymous() {
    for src in [
        "export default function () {}\n",
        "export default class {}\n",
        "export default () => 1;\n",
    ] {
        assert_eq!(stated(src, vec![]), StatedDefault::Anonymous, "{src}");
    }
}

#[test]
fn an_expression_a_missing_node_or_no_statement_is_unstated() {
    assert_eq!(
        stated("export default memo(Card);\n", vec![]),
        StatedDefault::Unstated
    );
    assert_eq!(
        stated("export default Ghost;\n", vec![]),
        StatedDefault::Unstated
    );
    assert_eq!(
        stated("export const x = 1;\n", vec![]),
        StatedDefault::Unstated
    );
}

#[test]
fn a_commented_out_statement_does_not_count() {
    let src =
        "// export default function Old() {}\n/* export default Older; */\nexport const x = 1;\n";
    let nodes = vec![decl(NodeKind::Function, "Old", "a.ts", 1, true)];
    assert_eq!(stated(src, nodes), StatedDefault::Unstated);
}

#[test]
fn of_several_statements_one_that_names_a_node_wins() {
    let src = "export default function () {}\nexport default Real;\n";
    let nodes = vec![decl(NodeKind::Constant, "Real", "a.ts", 2, false)];
    assert!(matches!(stated(src, nodes), StatedDefault::Node(n) if n.name == "Real"));
}

#[test]
fn a_file_that_is_not_script_has_no_statement() {
    let ctx = project(&[("a.json", "export default x\n")], vec![]);
    assert_eq!(
        stated_default_export("a.json", &ctx),
        StatedDefault::Unstated
    );
}
