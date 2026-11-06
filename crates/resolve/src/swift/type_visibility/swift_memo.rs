//! `SwiftMemo`: what the Swift type-visibility rules have worked out, kept for one resolver.

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

use crate::resolve::memo::Memo;
use super::re_exports::ReExports;
use crate::shared::Node;

/// The fork's `Memo`, one per context: dropped with `clear` when the graph changes (`clearSwiftTypeVisibility`).
#[derive(Debug, Default)]
pub struct SwiftMemo {
    pub(crate) extension: Memo<bool>,
    pub(crate) declaration: Memo<Option<Node>>,
    pub(crate) conformances: Memo<Vec<String>>,
    pub(crate) clauses: Memo<Vec<String>>,
    pub(crate) inherited: Memo<Arc<BTreeSet<String>>>,
    pub(crate) owners: Memo<Option<String>>,
    pub(crate) type_owners: Memo<Option<String>>,
    pub(crate) imports: Memo<Arc<BTreeSet<String>>>,
    /// Per caller file: the module names it sees through imports and `@_exported` re-exports.
    pub(crate) seen: Memo<Arc<BTreeSet<String>>>,
    pub(crate) lines: Memo<Option<Arc<Vec<String>>>>,
    /// The project's `@_exported import`s, read once.
    pub(crate) re_exports: Mutex<Option<Arc<ReExports>>>,
}
