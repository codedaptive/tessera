//! Vendored tree-sitter grammars, compiled once by this crate's build script: the kernel's seven from
//! `../kernel/grammars`, and those of languages the kernel lacks from this crate's `grammars/` (S-113, S-163 and
//! S-190).
//!
//! The kernel declares its seven functions itself (`kernel/src/langs.rs`) and calls them; for those this crate only has
//! to be linked, which `crates/kernel/src/lib.rs` ensures with `extern crate kernel_grammars`. The others are for the
//! extract crate of their language (S-113): `extract-terraform` calls `tree_sitter_terraform` and `extract-solidity`
//! calls `tree_sitter_solidity`; `tree_sitter_objc` is for `extract-objc`, and `tree_sitter_cfml`,
//! `tree_sitter_cfscript` and `tree_sitter_cfquery` are for `extract-cfml` (S-163), and `tree_sitter_cobol` and
//! `tree_sitter_vbnet` are for the extract crate's cobol and vbnet extractors (S-163), and `tree_sitter_arkts` is for
//! `extract-arkts` (S-190). Each returns the grammar's `TSLanguage` pointer.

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
    /// The Objective-C grammar (tree-sitter-objc v2.1.0, ABI 14; S-163).
    pub fn tree_sitter_objc() -> *const ();
    /// The CFML tag grammar (tree-sitter-cfml v0.26.29, ABI 15; S-163).
    pub fn tree_sitter_cfml() -> *const ();
    /// The CFScript grammar (tree-sitter-cfml v0.26.29, ABI 15; S-163).
    pub fn tree_sitter_cfscript() -> *const ();
    /// The CFQuery grammar (tree-sitter-cfml v0.26.29, ABI 15; S-163).
    pub fn tree_sitter_cfquery() -> *const ();
    /// The COBOL grammar (tree-sitter-cobol e99dbdc3 with the fork's patch, ABI 14; S-163). Its scanner.c also
    /// carries Tessera's build-only MSVC patch (fixed-size arrays in place of variable-length ones; recorded in
    /// grammars/SOURCES). Its C symbol is `tree_sitter_COBOL`, the name upstream's grammar declares.
    #[link_name = "tree_sitter_COBOL"]
    pub fn tree_sitter_cobol() -> *const ();
    /// The VB.NET grammar (tree-sitter-vbnet 538b7087 with the fork's patch, ABI 15; S-163).
    pub fn tree_sitter_vbnet() -> *const ();
    /// The ArkTS grammar (tree-sitter-arkts 0.2.0, ABI 14; S-190).
    pub fn tree_sitter_arkts() -> *const ();
}
