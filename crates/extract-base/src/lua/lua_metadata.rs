//! Lua's symbol metadata, fork 4fdda779 languages/lua.ts:87-90.

use super::lua_signature::lua_signature;
use super::LuaExtractor;
use crate::tree_sitter::MetadataHooks;
use ::tree_sitter::Node;

impl MetadataHooks for LuaExtractor {
    fn signature(&self, node: Node, source: &str) -> Option<String> {
        lua_signature(node, source)
    }
}
