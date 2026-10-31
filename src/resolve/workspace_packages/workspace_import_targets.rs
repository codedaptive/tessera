//! `WorkspaceImportTargets`: where an import of a project package lands.

/// Where an import of a workspace or path-dependency package lands, before any file is probed.
#[derive(Debug, Clone, PartialEq)]
pub struct WorkspaceImportTargets {
    /// The entries the package declares for the import, best first: what `exports` names for it in condition order,
    /// then, for the package root, its `main`-style fields.
    pub declared: Vec<String>,
    /// The package's directory plus the import's subpath (`packages/ui/widgets`), extension-less.
    pub directory: String,
    /// The package's directory.
    pub package_dir: String,
}
