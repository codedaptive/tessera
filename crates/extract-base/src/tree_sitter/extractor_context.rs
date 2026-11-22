//! Per-extraction state shared with language hooks. No source/path memo outlives this extraction.

use super::{CppBraceState, HookCaptureFrame, LanguageExtractor, PositionLayer};
use crate::ExtractCancel;
use ::kernel::ids::NodeIdAllocator;
use ::shared::ExtractionResult;
use std::collections::HashMap;

pub struct ExtractorContext<'a> {
    pub file_path: &'a str,
    pub source: &'a str,
    pub source_as_written: &'a str,
    /// Reads the walker tree's node positions as UTF-8 bytes of `source`; a reference, so a `WalkSource` built
    /// from it never borrows the context.
    pub layer: &'a PositionLayer,
    pub extractor: &'a dyn LanguageExtractor,
    /// The extraction's `updated_at` stamp, supplied by the caller, for every node the walk creates.
    pub updated_at: i64,
    /// The extraction's `CODEGRAPH_VALUE_REFS` switch, supplied by the caller; off means no same-file value references.
    pub value_refs: bool,
    pub result: ExtractionResult,
    pub node_stack: Vec<String>,
    pub ids: NodeIdAllocator,
    pub line_starts: Vec<usize>,
    pub(crate) dependencies: super::dependencies::DependencyState,
    /// One frame per active main-visitor hook call, innermost last; `walk_initializer` records its root here.
    pub(crate) hook_frames: Vec<HookCaptureFrame>,
    /// Memo for `owned_object_value`'s per-file gate: the minified-content scan reads the whole source.
    pub owns_objects: std::cell::OnceCell<bool>,
    /// C++ namespaces around the walk, outermost first; they lead every qualified name (tree-sitter.ts:2205-2225).
    pub namespace_prefix: Vec<String>,
    /// Owner ID to the qualified name that replaces the scope before it: a written scope or an object path.
    pub object_path_owners: HashMap<String, String>,
    /// Rust struct, union, enum or class declaration start byte (a UTF-8 byte of `source`, through the layer) to its extracted ID, for AST-scope impl lookup.
    pub rust_type_ids: HashMap<usize, String>,
    /// The re-export as-written verdict, asked at most once per file and only for a changed source.
    pub re_exports_as_written: Option<bool>,
    /// Import nodes minted by re-exports: they are not symbols for the parse-error warning.
    pub re_export_imports: usize,
    /// Visit a class, struct, union or enum defined in a variable declaration's type before the variables:
    /// enabled for C and Objective-C, and for C++ on a clean tree or one walked in brace scopes.
    pub walk_declared_types: bool,
    /// Set only for a C++ tree with errors whose source braces balance: the walk then takes namespaces and
    /// enclosing classes from the braces (tree-sitter.ts:1015-1017, 1498-1556).
    pub(crate) cpp_brace: Option<CppBraceState>,
    /// The Pascal walk's routine scopes, method index and pending name reads; empty for every other language.
    pub(crate) pascal: super::pascal::PascalWalkState,
    /// The extraction's cancel token: `visit_node` checks it before each visit and the walk checks it at its
    /// boundaries; a hook may set it to stop the walk.
    pub cancel: &'a ExtractCancel,
}
