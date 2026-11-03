//! `ReferenceResolver::new`.

use super::ReferenceResolver;
use crate::resolve::context::ResolutionContext;
use crate::resolve::rust::RustMemo;
use crate::resolve::swift::type_visibility::SwiftMemo;
use crate::resolve::type_parameters::TypeParameterMemo;

impl<'a> ReferenceResolver<'a> {
    /// A resolver over `ctx` with name matching only; add an import strategy with `with_imports`.
    pub fn new(ctx: &'a dyn ResolutionContext) -> Self {
        ReferenceResolver {
            ctx,
            imports: None,
            type_parameters: TypeParameterMemo::default(),
            swift: SwiftMemo::default(),
            rust: RustMemo::default(),
        }
    }
}
