//! `CppLookup`: what one C or C++ declared-type lookup reads, from where.

use super::cpp_base_memo::CppBaseMemo;
use super::cpp_includer_memo::CppIncluderMemo;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::shared::Node;

/// The site a declared type is written at and what its lookup reads (the fork's `CppNameSite` with `site.declared`,
/// cpp-supertypes.ts:208-233, and the `visible` it looks through): the graph, the resolver's memos of class bases and
/// of each file's includers, the import resolver that finds the file an `#include` names, the holder's file and the
/// reference's line, and which declarations code there can see.
pub(super) struct CppLookup<'a> {
    pub(super) ctx: &'a dyn ResolutionContext,
    pub(super) bases: &'a CppBaseMemo,
    pub(super) includers: &'a CppIncluderMemo,
    pub(super) imports: &'a JsImportResolver,
    pub(super) file: &'a str,
    pub(super) line: u32,
    pub(super) visible: &'a dyn Fn(&Node) -> bool,
}
