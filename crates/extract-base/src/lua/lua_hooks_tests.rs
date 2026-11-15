// Fork 4fdda779 languages/lua.ts:92-154: the walker hooks answer with the table receiver and claim `require`.
use super::parse_lua_tests::{first_of_kind, parse};
use super::LuaExtractor;
use crate::tree_sitter::LanguageHooks;

#[test]
fn zut_the_receiver_hook_names_the_table() {
    let source = "function t:m() end";
    let tree = parse(source);
    let declaration = first_of_kind(tree.root_node(), "function_declaration");
    assert_eq!(LuaExtractor.receiver_type(declaration, source).as_deref(), Some("t"));
}

#[test]
fn zut_the_visit_hook_claims_a_require_call_only() {
    let result = crate::tree_sitter::extract_tree_sitter("m.lua", "require(\"a\")\nprint(1)\n", &LuaExtractor);
    let imports: Vec<_> = result.nodes.iter().filter(|n| n.kind == ::shared::NodeKind::Import).map(|n| n.name.as_str()).collect();
    assert_eq!(imports, ["a"]);
}
