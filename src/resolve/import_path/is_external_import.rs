//! `is_external_import`: whether a specifier names a package from outside the project.

use super::is_esm_language::is_esm_language;
use crate::resolve::context::ResolutionContext;
use crate::resolve::project_config::ProjectConfig;
use crate::resolve::workspace_packages::resolve_workspace_import;
use crate::shared::Language;

/// Node built-ins an ES module imports bare, that no project file can be.
const BUILTINS: &[&str] = &[
    "fs",
    "path",
    "os",
    "crypto",
    "http",
    "https",
    "url",
    "util",
    "events",
    "stream",
    "child_process",
    "buffer",
];

/// Whether `import_path`, written in a file of `language`, is an npm package or a built-in rather than a project file.
/// Relative specifiers, workspace members (`@scope/ui`, `@scope/ui/widgets`) and specifiers under a project alias
/// prefix are local (a catch-all `"*"` has an empty prefix and proves nothing); every other bare specifier is a
/// package. `from_file` lets a package another package depends on by path (`"shared": "file:../common"`) count as the
/// project's for the files under the manifest that declares it. Only the ES-module family is read here.
pub fn is_external_import(
    import_path: &str,
    language: Language,
    ctx: &dyn ResolutionContext,
    cfg: &ProjectConfig,
    from_file: Option<&str>,
) -> bool {
    if import_path.starts_with('.') {
        return false;
    }
    let member = cfg
        .workspace(ctx)
        .and_then(|ws| resolve_workspace_import(import_path, ws, from_file));
    if member.is_some() || !is_esm_language(language) {
        return false;
    }
    if BUILTINS.contains(&import_path) {
        return true;
    }
    let prefixed = cfg.aliases(ctx).is_some_and(|aliases| {
        aliases
            .patterns
            .iter()
            .any(|p| !p.prefix.is_empty() && import_path.starts_with(&p.prefix))
    });
    if prefixed {
        return false;
    }
    !["@/", "~/", "src/"]
        .iter()
        .any(|local| import_path.starts_with(local))
}
