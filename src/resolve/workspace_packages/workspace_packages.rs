//! `WorkspacePackages`: the packages of a monorepo, by name.

use std::collections::BTreeMap;

use super::package_entries::PackageEntries;

/// Workspace member packages, ohpm `file:` dependencies and path dependencies (fork `WorkspacePackages`); every path
/// is project-relative and `/`-separated.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct WorkspacePackages {
    /// Package name to its directory: the workspace members, ohpm's `file:` dependencies and the root package.json's
    /// path dependencies. The first declaration of a name wins.
    pub by_name: BTreeMap<String, String>,
    /// Member name to its declared entry file, when the member's `oh-package.json5` names one (`"main"`).
    pub entry_by_name: BTreeMap<String, String>,
    /// The entries an npm-style package's package.json declares, by the package's directory.
    pub entries_by_dir: BTreeMap<String, PackageEntries>,
    /// The path dependencies a package.json below the root declares: its directory, then dependency name to target
    /// directory. Seen only from the files under that manifest.
    pub scoped_by_name: BTreeMap<String, BTreeMap<String, String>>,
}
