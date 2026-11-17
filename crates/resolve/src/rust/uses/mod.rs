//! What a Rust file's `use`s bind, read from its text (fork `name-matcher.ts`'s `rustUsesOf` and its helpers): each
//! name a project `use` binds with the paths that bind it, the standard library's apart, the globs, the names brought
//! in from outside the project, the block each `use` is written in (a function's body binds a name there alone; a
//! macro's braces are the scope around them), the inline modules (`mod tests { … }`), the out-of-line ones with and
//! without a `#[path]`, and whether the file starts a binary of its own.

mod is_pub_use;
mod is_rust_macro_brace;
mod path_mods;
mod plain_mods;
mod record_use;
mod rust_block_at;
mod rust_code_braces;
mod rust_mod_block;
mod rust_mod_blocks;
mod rust_starts_binary;
mod rust_std_roots;
mod rust_use_path;
mod rust_use_scope;
mod rust_use_scopes;
mod rust_use_tree_bindings;
mod rust_uses;
mod rust_uses_of;
mod use_leaves;
mod use_statements;
mod use_tree_words;
pub(crate) use rust_block_at::rust_block_at;
pub(crate) use rust_mod_block::RustModBlock;
pub(crate) use rust_std_roots::RUST_STD_ROOTS;
pub(crate) use rust_use_path::RustUsePath;
pub(crate) use rust_uses::RustUses;
pub(crate) use rust_uses_of::rust_uses_of;
#[cfg(test)]
mod is_pub_use_tests;
#[cfg(test)]
mod is_rust_macro_brace_tests;
#[cfg(test)]
mod path_mods_tests;
#[cfg(test)]
mod plain_mods_tests;
#[cfg(test)]
mod record_use_tests;
#[cfg(test)]
mod rust_block_at_tests;
#[cfg(test)]
mod rust_code_braces_tests;
#[cfg(test)]
mod rust_mod_blocks_tests;
#[cfg(test)]
mod rust_starts_binary_tests;
#[cfg(test)]
mod rust_use_scopes_tests;
#[cfg(test)]
mod rust_use_tree_bindings_tests;
#[cfg(test)]
mod rust_uses_of_tests;
#[cfg(test)]
mod use_leaves_tests;
#[cfg(test)]
mod use_statements_tests;
#[cfg(test)]
mod use_tree_words_tests;
