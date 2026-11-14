//! `looks_like_project_root`: whether a directory carries a workspace or project manifest (the fork's
//! `looksLikeProjectRoot` and `WORKSPACE_ROOT_MANIFESTS` in `src/directory.ts`).

use std::path::Path;

/// Manifests that mark a directory as a project or workspace root, in the fork's order. The caller gates the
/// sub-project down-scan on one of these (`find_indexed_subproject_roots` does not), so a non-project working
/// directory is a cheap no-op, not a deep crawl.
const WORKSPACE_ROOT_MANIFESTS: [&str; 18] = [
    "package.json", "pnpm-workspace.yaml", "lerna.json", "nx.json", "turbo.json",
    "go.work", "go.mod", "Cargo.toml", "pom.xml", "build.gradle", "build.gradle.kts",
    "settings.gradle", "pyproject.toml", "composer.json", "Gemfile", "rush.json",
    "WORKSPACE", "WORKSPACE.bazel",
];

/// Whether any workspace manifest exists in `dir`, as a file or a directory (symlinks followed, like
/// `existsSync`). The fork's helper is private and its caller, `planFrontload`, is the server's; it is
/// public here so the server crate can call it.
pub fn looks_like_project_root(dir: &Path) -> bool {
    WORKSPACE_ROOT_MANIFESTS.iter().any(|manifest| dir.join(manifest).exists())
}
