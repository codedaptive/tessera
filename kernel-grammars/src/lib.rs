//! The kernel's five vendored tree-sitter grammars, compiled by this crate's build script from `../kernel/grammars`.
//!
//! The kernel declares these functions itself (`kernel/src/langs.rs`) and calls them; this crate only has to be
//! linked, which tessera's `src/lib.rs` ensures with `extern crate kernel_grammars`. Each returns the grammar's
//! `TSLanguage` pointer.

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
}
