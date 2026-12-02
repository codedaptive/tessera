//! `VbProjectInfo`: what a VB.NET project file says about every file of the project.

/// A VB.NET project's root namespace and project-wide imports, lowercased (fork `VbProjectInfo`,
/// vbnet-receivers.ts:643-648).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct VbProjectInfo {
    /// The root namespace every file of the project declares its namespaces inside, as segments.
    pub(crate) root: Vec<String>,
    /// The namespaces the project imports into every file (`<Import Include="…" />`).
    pub(crate) imports: Vec<String>,
}
