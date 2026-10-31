//! `ProjectConfig`: the per-run cache of the project's import configuration.

use std::cell::{OnceCell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use super::manifest_scope::ManifestScope;
use crate::resolve::path_aliases::AliasMap;
use crate::resolve::workspace_packages::WorkspacePackages;

/// Reads the root aliases, the workspace packages, the nearest aliases of a directory and the manifest scope of a
/// directory on first use and keeps them. A run holds one; build a new one after the files change. Every read goes
/// through the `ResolutionContext` passed to the accessor, so one `ProjectConfig` serves one context.
#[derive(Default)]
pub struct ProjectConfig {
    pub(super) root_aliases: OnceCell<Option<AliasMap>>,
    pub(super) workspace: OnceCell<Option<WorkspacePackages>>,
    pub(super) nearest: RefCell<HashMap<String, Option<Rc<AliasMap>>>>,
    pub(super) scopes: RefCell<HashMap<String, Rc<ManifestScope>>>,
}
