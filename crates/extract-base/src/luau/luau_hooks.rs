//! Luau's walker hooks: Lua's unchanged (fork 4fdda779 languages/luau.ts:16, `...luaExtractor`).

use super::LuauExtractor;
use crate::lua::{lua_receiver_type, lua_visit_node};
use crate::tree_sitter::{ExtractorContext, LanguageHooks};
use ::tree_sitter::Node;

impl LanguageHooks for LuauExtractor {
    fn visit_node(&self, node: Node, ctx: &mut ExtractorContext) -> bool {
        lua_visit_node(node, ctx)
    }
    fn receiver_type(&self, node: Node, source: &str) -> Option<String> {
        lua_receiver_type(node, source)
    }
}
