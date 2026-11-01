//! `ReExports`: the project's `@_exported import`s.

use std::collections::{BTreeMap, BTreeSet};

/// The project's `@_exported import`s, by the module that declares them: `by_identity` maps a module's
/// `swift_module_identity` to the module names its files re-export, and `by_name` a module's c99name to the identities
/// of the modules of that name that re-export anything (two packages may each have a `Core` target).
#[derive(Debug, Default)]
pub(crate) struct ReExports {
    pub(crate) by_identity: BTreeMap<String, BTreeSet<String>>,
    pub(crate) by_name: BTreeMap<String, BTreeSet<String>>,
}
