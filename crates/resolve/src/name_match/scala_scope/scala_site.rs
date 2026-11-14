//! `ScalaSite`: the facts about a bare Scala call's site that decide which members it can mean.

use std::cell::OnceCell;
use std::collections::HashSet;

use super::scala_imports::ScalaImports;
use super::scala_shape::ScalaShape;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::UnresolvedRef;

/// One Scala reference's site. Each fact is read at most once, when a candidate first needs it: the facts belong to
/// the reference, so every candidate shares them. Files are read through the resolver's `memo`. Built by
/// `ScalaSite::new`; asked with `ScalaSite::admits`.
pub(crate) struct ScalaSite<'a> {
    pub(super) r: &'a UnresolvedRef,
    pub(super) ctx: &'a dyn ResolutionContext,
    pub(super) memo: &'a ExactNameMemo,
    pub(super) shape: OnceCell<ScalaShape>,
    /// The lines of the definition that binds the name itself (`scala_local_binder`).
    pub(super) binder: OnceCell<Option<(u32, u32)>>,
    pub(super) imports: OnceCell<ScalaImports>,
    pub(super) imported_supertypes: OnceCell<HashSet<String>>,
    pub(super) enclosing_types: OnceCell<Option<HashSet<String>>>,
}
