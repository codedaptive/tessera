// Fork 4fdda779 languages/luau.ts:16: Luau keeps Lua's receiver and `require` hooks.
use super::parse_luau_tests::{first_of_kind, parse};
use super::LuauExtractor;
use crate::tree_sitter::LanguageHooks;
use ::shared::{EdgeKind, NodeKind, ReferenceKind};

#[test]
fn zut_the_receiver_hook_names_the_table() {
    let source = "function Signal.new(): Signal end";
    let tree = parse(source);
    let declaration = first_of_kind(tree.root_node(), "function_declaration");
    assert_eq!(LuauExtractor.receiver_type(declaration, source).as_deref(), Some("Signal"));
}

#[test]
fn zut_an_instance_path_require_is_an_import_named_by_its_field() {
    let result = crate::tree_sitter::extract_tree_sitter("m.luau", "local Signal = require(script.Parent.Signal)\n", &LuauExtractor);
    let imports: Vec<_> = result.nodes.iter().filter(|n| n.kind == NodeKind::Import).map(|n| (n.name.as_str(), n.signature.as_deref())).collect();
    assert_eq!(imports, [("Signal", Some("require(script.Parent.Signal)"))]);
    let refs: Vec<_> = result
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::Imports))
        .map(|r| (r.reference_name.as_str(), r.line, r.column))
        .collect();
    assert_eq!(refs, [("Signal", 1, 15)]);
}
