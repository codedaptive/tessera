//! Luau's walker hooks: Lua's unchanged (fork 4fdda779 languages/luau.ts:17, `...luaExtractor`).

use super::LuauExtractor;
use crate::lua::{lua_receiver_type, lua_visit_node};
use crate::tree_sitter::{ExtractorContext, LanguageHooks};
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

impl LanguageHooks for LuauExtractor {
    fn visit_node(&self, node: Node, ctx: &mut ExtractorContext) -> bool {
        lua_visit_node(node, ctx)
    }
    fn receiver_type(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        lua_receiver_type(node, source)
    }
}
