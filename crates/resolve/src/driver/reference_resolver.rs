//! `ReferenceResolver`: resolves unresolved references against a `ResolutionContext`.

use ::resolve_base::driver::import_strategy::ImportStrategy;
use crate::cpp::CMacroRenameMemo;
use crate::cpp::CppBaseMemo;
use crate::cpp::CppIncluderMemo;
use crate::cpp::CppMacroMemo;
use crate::cpp::CppTemplateMemo;
use crate::cpp::CppUsingMemo;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use crate::frameworks::FrameworkRegistry;
use crate::frameworks::FrameworkResolver;
use crate::name_match::ExactNameMemo;
use crate::name_match::LuaMemo;
use super::go::GoMemo;
use super::pascal::PascalMemo;
use crate::rust::RustMemo;
use crate::swift::type_visibility::SwiftMemo;
use ::resolve_base::type_parameters::TypeParameterMemo;
use ::shared::Language;
use std::{cell::RefCell, collections::HashMap, sync::{Arc, Mutex}};

/// The resolution driver: reads the graph, owns a framework registry and optionally uses an import
/// strategy. `new` detects built-in frameworks; `with_frameworks` replaces that registry and
/// redetects. Add imports with `with_imports`, then call `resolve_all` and `create_edges`. The name
/// matcher keeps its own import resolver for the run (`type_imports`), with the project
/// configuration it loads; `clear_caches` replaces it.
pub struct ReferenceResolver<'a> {
    pub(super) ctx: &'a dyn ResolutionContext,
    /// This resolver's run id (`next_run_id`), entered by `resolve_one`; the per-thread memos of
    /// the run (`RunLruMemo`) answer only within it, and `clear_caches` takes a new one.
    pub(super) run: u64,
    pub(super) imports: Option<&'a dyn ImportStrategy>,
    pub(super) type_parameters: TypeParameterMemo,
    pub(super) cpp_templates: CppTemplateMemo,
    pub(super) cpp_usings: CppUsingMemo,
    pub(super) cpp_bases: CppBaseMemo,
    pub(super) c_macro_renames: CMacroRenameMemo,
    pub(super) cpp_includers: CppIncluderMemo,
    pub(super) cpp_macros: CppMacroMemo,
    pub(super) swift: SwiftMemo,
    pub(super) rust: RustMemo,
    pub(super) exact: ExactNameMemo,
    pub(super) go: GoMemo,
    /// The Pascal scope rules' memos for the run: the parenless matcher's and the call gate's (see
    /// `resolve_one`).
    pub(super) pascal: PascalMemo,
    /// The Lua rules' memos for the run: the project's Lua and Luau files and the require-alias
    /// module members.
    pub(super) lua: LuaMemo,
    /// The name matcher's own import resolver for typed JS calls, kept for the run as the fork
    /// keeps its config on the resolver (index.ts:461, :485).
    pub(super) type_imports: JsImportResolver,
    /// Per Razor file, the `@using` namespaces in scope for it, read once for the run as the fork's
    /// `razorUsingsCache` (index.ts:385, :3909-3927); read by `resolve_razor_using`.
    pub(super) razor_usings: Mutex<HashMap<String, Arc<Vec<String>>>>,
    pub(super) frameworks: FrameworkRegistry,
    pub(super) detected_frameworks: Vec<Arc<dyn FrameworkResolver>>,
    pub(super) frameworks_by_language: RefCell<HashMap<Language, Vec<Arc<dyn FrameworkResolver>>>>,
}
