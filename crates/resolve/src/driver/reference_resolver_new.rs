//! `ReferenceResolver::new`.

use super::ReferenceResolver;
use crate::resolve::context::ResolutionContext;
use crate::resolve::frameworks::FrameworkRegistry;
use crate::resolve::rust::RustMemo;
use crate::resolve::swift::type_visibility::SwiftMemo;
use crate::resolve::type_parameters::TypeParameterMemo;

impl<'a> ReferenceResolver<'a> {
    /// A resolver over `ctx` with the detected built-in frameworks; add imports with `with_imports`.
    pub fn new(ctx: &'a dyn ResolutionContext) -> Self {
        let mut resolver = ReferenceResolver {
            ctx,
            imports: None,
            type_parameters: TypeParameterMemo::default(),
            swift: SwiftMemo::default(),
            rust: RustMemo::default(),
            frameworks: FrameworkRegistry::default(),
            detected_frameworks: Vec::new(),
            frameworks_by_language: Default::default(),
        };
        resolver.initialize();
        resolver
    }
}
