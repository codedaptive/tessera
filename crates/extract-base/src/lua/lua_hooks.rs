//! Lua's walker hooks, fork 4fdda779 languages/lua.ts:95-102 (getReceiverType) and 108-154 (visitNode).

use super::lua_receiver_type::lua_receiver_type;
use super::lua_visit_node::lua_visit_node;
use super::LuaExtractor;
use crate::tree_sitter::{ExtractorContext, LanguageHooks};
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

impl LanguageHooks for LuaExtractor {
    fn visit_node(&self, node: Node, ctx: &mut ExtractorContext) -> bool {
        lua_visit_node(node, ctx)
    }
    fn receiver_type(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        lua_receiver_type(node, source)
    }
}
