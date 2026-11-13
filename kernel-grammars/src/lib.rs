//! Vendored tree-sitter grammars, compiled once by this crate's build script: the kernel's five from
//! `../kernel/grammars`, and the grammars of languages the kernel lacks from this crate's `grammars/` (S-113).
//!
//! The kernel declares its five functions itself (`kernel/src/langs.rs`) and calls them; for those this crate only has
//! to be linked, which `crates/kernel/src/lib.rs` ensures with `extern crate kernel_grammars`. The others are for the
//! extract crate of their language (S-113): `extract-terraform` calls `tree_sitter_terraform`; `tree_sitter_solidity` is
//! pinned now, and `extract-solidity` uses it when it lands. Each returns the grammar's `TSLanguage` pointer.

extern "C" {
    /// The Kotlin grammar.
    pub fn tree_sitter_kotlin() -> *const ();
    /// The Lua grammar.
    pub fn tree_sitter_lua() -> *const ();
    /// The Scala grammar.
    pub fn tree_sitter_scala() -> *const ();
    /// The Dart grammar.
    pub fn tree_sitter_dart() -> *const ();
    /// The Swift grammar.
    pub fn tree_sitter_swift() -> *const ();
    /// The Terraform dialect of the HCL grammar (tree-sitter-hcl v1.2.0, ABI 15; S-113).
    pub fn tree_sitter_terraform() -> *const ();
    /// The Solidity grammar (tree-sitter-solidity b239a95, ABI 14; S-113).
    pub fn tree_sitter_solidity() -> *const ();
}
