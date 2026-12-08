//! `ReferenceResolver::new`.

use super::ReferenceResolver;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use crate::cpp::CMacroRenameMemo;
use crate::cpp::CppBaseMemo;
use crate::cpp::CppIncluderMemo;
use crate::cpp::CppMacroMemo;
use crate::cpp::CppTemplateMemo;
use crate::cpp::CppUsingMemo;
use crate::frameworks::FrameworkRegistry;
use crate::name_match::ExactNameMemo;
use crate::name_match::LuaMemo;
use super::go::GoMemo;
use super::pascal::PascalMemo;
use crate::rust::RustMemo;
use crate::swift::type_visibility::SwiftMemo;
use ::resolve_base::type_parameters::TypeParameterMemo;
use std::sync::Mutex;

impl<'a> ReferenceResolver<'a> {
    /// A resolver over `ctx` with the detected built-in frameworks; add imports with
    /// `with_imports`.
    pub fn new(ctx: &'a dyn ResolutionContext) -> Self {
        let mut resolver = ReferenceResolver {
            ctx,
            run: 0,
            imports: None,
            type_parameters: TypeParameterMemo::default(),
            cpp_templates: CppTemplateMemo::default(),
            cpp_usings: CppUsingMemo::default(),
            cpp_bases: CppBaseMemo::default(),
            c_macro_renames: CMacroRenameMemo::default(),
            cpp_includers: CppIncluderMemo::default(),
            cpp_macros: CppMacroMemo::default(),
            swift: SwiftMemo::default(),
            rust: RustMemo::default(),
            exact: ExactNameMemo::default(),
            go: GoMemo::default(),
            pascal: PascalMemo::default(),
            lua: LuaMemo::default(),
            type_imports: JsImportResolver::new(),
            razor_usings: Mutex::default(),
            frameworks: FrameworkRegistry::default(),
            detected_frameworks: Vec::new(),
            frameworks_by_language: Default::default(),
        };
        resolver.initialize();
        resolver
    }
}
