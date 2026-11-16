//! Lua's walker mappings, hooks and metadata, from languages/lua.ts at 4fdda779. Luau's walker shares the
//! receiver and `require` hooks.

mod lua_extractor;
mod lua_hooks;
mod lua_language;
mod lua_metadata;
mod lua_receiver_type;
mod lua_require_module;
mod lua_signature;
mod lua_visit_node;

pub use lua_extractor::LuaExtractor;
pub(crate) use lua_receiver_type::lua_receiver_type;
pub(crate) use lua_visit_node::lua_visit_node;

#[cfg(test)]
mod parse_lua_tests;
#[cfg(test)]
mod lua_extractor_tests;
#[cfg(test)]
mod lua_hooks_tests;
#[cfg(test)]
mod lua_language_tests;
#[cfg(test)]
mod lua_metadata_tests;
#[cfg(test)]
mod lua_receiver_type_tests;
#[cfg(test)]
mod lua_require_module_tests;
#[cfg(test)]
mod lua_signature_tests;
#[cfg(test)]
mod lua_visit_node_tests;
