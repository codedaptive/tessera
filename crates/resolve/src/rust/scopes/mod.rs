//! A Rust file's blocks, functions and local bindings, read from its text (fork `rust-scopes.ts`): every parameter of a
//! function or a closure, `let`, `if let` / `while let`, `let … else`, `for` and match-arm binding, where it is visible,
//! and what the source writes of its type there. A reader, not a parser: comments and the contents of strings and
//! characters are blanked first (byte offsets and newlines kept), brackets are paired, and each form is read from its
//! keyword. A name a pattern may bind is bound, typed or not, so that it hides the declarations around it. Offsets are
//! bytes (the fork's are UTF-16 units).

mod angle_close;
mod bind_closures;
mod bind_fors;
mod bind_lets;
mod bind_matches;
mod bind_param;
mod bind_pattern;
mod blank_rust_code;
mod block_at;
mod brace_events;
mod expression_end;
mod ident_at;
mod is_binding_name;
mod is_ident_char;
mod opens_closure;
mod pair_brackets;
mod read_fns;
mod read_impls;
mod read_path;
mod read_rust_bindings;
mod read_rust_scopes;
mod rust_binding;
mod rust_binding_at;
mod rust_binding_kind;
mod rust_bounds_of;
mod rust_fn;
mod rust_fn_at;
mod rust_impl_at;
mod rust_impl_block;
mod rust_inner_block_at;
mod rust_pattern_site;
mod rust_scopes;
mod simple_binding;
mod skip_space;
mod split_rust_top_level;
mod split_top;
mod top_colon;
mod walk_pattern;
mod walk_top;
mod word_at;
mod word_hits;

pub(crate) use angle_close::angle_close;
pub(crate) use blank_rust_code::blank_rust_code;
pub(crate) use ident_at::ident_at;
pub(crate) use read_rust_scopes::read_rust_scopes;
pub(crate) use rust_binding::RustBinding;
pub(crate) use rust_binding_at::rust_binding_at;
pub(crate) use rust_binding_kind::RustBindingKind;
pub(crate) use rust_bounds_of::rust_bounds_of;
pub(crate) use rust_fn_at::rust_fn_at;
pub(crate) use rust_impl_at::rust_impl_at;
pub(crate) use rust_inner_block_at::rust_inner_block_at;
pub(crate) use rust_pattern_site::RustPatternSite;
pub(crate) use rust_scopes::RustScopes;
pub(crate) use skip_space::skip_space;
pub(crate) use split_rust_top_level::split_rust_top_level;
pub(crate) use word_hits::word_hits;

#[cfg(test)]
mod angle_close_tests;
#[cfg(test)]
mod bind_closures_tests;
#[cfg(test)]
mod bind_fors_tests;
#[cfg(test)]
mod bind_lets_tests;
#[cfg(test)]
mod bind_matches_tests;
#[cfg(test)]
mod bind_param_tests;
#[cfg(test)]
mod bind_pattern_tests;
#[cfg(test)]
mod blank_rust_code_tests;
#[cfg(test)]
mod block_at_tests;
#[cfg(test)]
mod brace_events_tests;
#[cfg(test)]
mod expression_end_tests;
#[cfg(test)]
mod ident_at_tests;
#[cfg(test)]
mod is_binding_name_tests;
#[cfg(test)]
mod is_ident_char_tests;
#[cfg(test)]
mod opens_closure_tests;
#[cfg(test)]
mod pair_brackets_tests;
#[cfg(test)]
mod read_fns_tests;
#[cfg(test)]
mod read_impls_tests;
#[cfg(test)]
mod read_path_tests;
#[cfg(test)]
mod read_rust_bindings_tests;
#[cfg(test)]
mod read_rust_scopes_tests;
#[cfg(test)]
mod rust_binding_at_tests;
#[cfg(test)]
mod rust_bounds_of_tests;
#[cfg(test)]
mod rust_fn_at_tests;
#[cfg(test)]
mod rust_impl_at_tests;
#[cfg(test)]
mod rust_inner_block_at_tests;
#[cfg(test)]
mod simple_binding_tests;
#[cfg(test)]
mod skip_space_tests;
#[cfg(test)]
mod split_rust_top_level_tests;
#[cfg(test)]
mod split_top_tests;
#[cfg(test)]
mod top_colon_tests;
#[cfg(test)]
mod walk_pattern_tests;
#[cfg(test)]
mod walk_top_tests;
#[cfg(test)]
mod word_at_tests;
#[cfg(test)]
mod word_hits_tests;
