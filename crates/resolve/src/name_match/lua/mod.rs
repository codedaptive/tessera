//! Lua and Luau name-match rules (fork `name-matcher.ts`): the receiver step of a member call, with the `a:b` method
//! call split beside the dotted one (`match_lua_receiver`), and the calls through a Lua library (`is_lua_library_call`)
//! that the by-name guess leaves to the library; a bare call through a `local` alias or to a Lua global
//! (`match_lua_bare_call`), what a `local` declaration is (`is_lua_local`, which visibility reads), and the run's memo
//! (`LuaMemo`, with the file a `require` loads).

mod is_lua_library_call;
mod is_lua_local;
mod lua_alias_expr;
mod lua_alias_target;
mod lua_global_functions;
mod lua_library_tables;
mod lua_local_decl;
mod lua_memo;
mod lua_memo_require_file_node;
mod lua_module_member;
mod match_lua_bare_call;
mod match_lua_receiver;
mod split_lua_method_ref;
mod strip_lua_comments;
pub(crate) use is_lua_library_call::is_lua_library_call;
pub(crate) use is_lua_local::is_lua_local;
pub use lua_memo::LuaMemo;
pub(crate) use match_lua_bare_call::match_lua_bare_call;
pub(crate) use match_lua_receiver::match_lua_receiver;
#[cfg(test)]
mod is_lua_library_call_tests;
#[cfg(test)]
mod is_lua_local_tests;
#[cfg(test)]
mod lua_alias_expr_tests;
#[cfg(test)]
mod lua_alias_target_tests;
#[cfg(test)]
mod lua_local_decl_tests;
#[cfg(test)]
mod lua_memo_require_file_node_tests;
#[cfg(test)]
mod lua_module_member_tests;
#[cfg(test)]
mod match_lua_bare_call_tests;
#[cfg(test)]
mod match_lua_receiver_tests;
#[cfg(test)]
mod split_lua_method_ref_tests;
#[cfg(test)]
mod strip_lua_comments_tests;
