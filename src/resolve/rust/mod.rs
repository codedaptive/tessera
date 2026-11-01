//! Rust resolution: what a bare Rust name or a path can mean where it is written.
//!
//! - `scopes` a file's blocks, functions and local bindings, read from its text (fork `rust-scopes.ts`).
//! - `cargo` the project's crates and their dependencies, read from the Cargo manifests (fork
//!   `frameworks/cargo-workspace.ts`'s readers and `name-matcher.ts`'s crate graph).
//! - `uses` what a file's `use`s bind, and its inline modules.
//! - `modules` the module tree, walked as Rust does: a path's module, a module's items, the `use`s in scope.
//! - `scope` what a bare name or a path means where it is written: the scope filter and gate, the names the scope
//!   binds (a local, a rename), a path's item, a name from the standard library.
//!
//! What the rules read is kept in a `RustMemo` on the resolver (`ReferenceResolver::clear_caches` drops it).

pub(crate) mod cargo;
pub(crate) mod modules;
pub(crate) mod scope;
pub(crate) mod scopes;
pub(crate) mod uses;

mod rust_byte_column;
mod rust_cx;
mod rust_lines_of;
mod rust_memo;
mod rust_memo_clear;

pub(crate) use rust_byte_column::rust_byte_column;
pub(crate) use rust_cx::RustCx;
pub(crate) use rust_lines_of::rust_lines_of;
pub use rust_memo::RustMemo;

#[cfg(test)]
mod rust_byte_column_tests;
#[cfg(test)]
mod rust_lines_of_tests;
#[cfg(test)]
mod rust_memo_clear_tests;
