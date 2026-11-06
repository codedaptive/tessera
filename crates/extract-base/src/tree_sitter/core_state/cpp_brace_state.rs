//! What a C++ file whose tree has errors is walked in: its source braces (f2b04c92 tree-sitter.ts:1015-1017).

use crate::cppmacro::CppBraceScopes;
use crate::cppmacro::NestedIntervals;
use std::collections::HashSet;

/// The scan reads UTF-16 offsets, the tree byte offsets; `utf16_at` maps each byte offset of the parsed source
/// (and its end) to its UTF-16 offset.
pub(crate) struct CppBraceState {
    pub scopes: CppBraceScopes,
    /// Class-like bodies opened as scopes during the walk, each holding its node ID.
    pub class_scopes: NestedIntervals<String>,
    pub class_scope_ids: HashSet<String>,
    pub utf16_at: Vec<usize>,
}
