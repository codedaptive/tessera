//! Interface classification and the import hook's outcomes.

use super::test_support::{refs, run, with_first};
use super::CfscriptExtractor;
use ::extract_base::tree_sitter::LanguageHooks;
use ::shared::{EdgeKind, NodeKind};

#[test]
fn zut_classify_class_reads_the_first_token() {
    let hooks = CfscriptExtractor;
    assert_eq!(with_first("interface { }", "component", |n, _| hooks.classify_class(n)), NodeKind::Interface);
    assert_eq!(with_first("component { }", "component", |n, _| hooks.classify_class(n)), NodeKind::Class);
}

#[test]
fn zit_component_scope_includes_and_imports_are_import_nodes_with_references() {
    let source = "import com.foo.Bar;\ncomponent {\n include \"formlistshared.cfm\";\n include \"#v#\";\n}\n";
    let result = run("f.cfc", source);
    assert_eq!(refs(&result, EdgeKind::Imports), vec![("com.foo.Bar", 1), ("formlistshared.cfm", 3)]);
    let imports: Vec<&str> = result.nodes.iter().filter(|n| n.kind == NodeKind::Import).map(|n| n.name.as_str()).collect();
    assert_eq!(imports, vec!["com.foo.Bar", "formlistshared.cfm"]);
}
