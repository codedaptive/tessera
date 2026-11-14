//! `ReferenceResolver`: resolves unresolved references against a `ResolutionContext`.

use ::resolve_base::driver::import_strategy::ImportStrategy;
use ::resolve_base::context::ResolutionContext;
use crate::frameworks::FrameworkRegistry;
use crate::frameworks::FrameworkResolver;
use crate::name_match::ExactNameMemo;
use super::go::GoMemo;
use crate::rust::RustMemo;
use crate::swift::type_visibility::SwiftMemo;
use ::resolve_base::type_parameters::TypeParameterMemo;
use ::shared::Language;
use std::{cell::RefCell, collections::HashMap, sync::Arc};

/// The resolution driver: reads the graph, owns a framework registry and optionally uses an import strategy.
/// `new` detects built-in frameworks; `with_frameworks` replaces that registry and redetects. Add imports with
/// `with_imports`, then call `resolve_all` and `create_edges`.
pub struct ReferenceResolver<'a> {
    pub(super) ctx: &'a dyn ResolutionContext,
    pub(super) imports: Option<&'a dyn ImportStrategy>,
    pub(super) type_parameters: TypeParameterMemo,
    pub(super) swift: SwiftMemo,
    pub(super) rust: RustMemo,
    pub(super) exact: ExactNameMemo,
    pub(super) go: GoMemo,
    pub(super) frameworks: FrameworkRegistry,
    pub(super) detected_frameworks: Vec<Arc<dyn FrameworkResolver>>,
    pub(super) frameworks_by_language: RefCell<HashMap<Language, Vec<Arc<dyn FrameworkResolver>>>>,
}
