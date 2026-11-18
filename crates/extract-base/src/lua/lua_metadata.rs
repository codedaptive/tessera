//! Lua's symbol metadata, fork 4fdda779 languages/lua.ts:86-89.

use super::lua_signature::lua_signature;
use super::LuaExtractor;
use crate::tree_sitter::MetadataHooks;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

impl MetadataHooks for LuaExtractor {
    fn signature(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        lua_signature(node, source)
    }
}
