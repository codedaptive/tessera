//! `ReferenceResolver`: resolves unresolved references against a `ResolutionContext`.

use super::import_strategy::ImportStrategy;
use crate::resolve::context::ResolutionContext;
use crate::resolve::rust::RustMemo;
use crate::resolve::swift::type_visibility::SwiftMemo;
use crate::resolve::type_parameters::TypeParameterMemo;

/// The resolution driver (fork `ReferenceResolver`, the core): holds the graph to read and, optionally, the import
/// strategy. Build it with `new`, add imports with `with_imports`, then call `resolve_all` and `create_edges`.
pub struct ReferenceResolver<'a> {
    pub(super) ctx: &'a dyn ResolutionContext,
    pub(super) imports: Option<&'a dyn ImportStrategy>,
    pub(super) type_parameters: TypeParameterMemo,
    pub(super) swift: SwiftMemo,
    pub(super) rust: RustMemo,
}
