//! `resolve_import_path`: the project file an import specifier names.

use super::is_esm_language::is_esm_language;
use super::is_external_import::is_external_import;
use super::resolve_aliased_import::resolve_aliased_import;
use super::resolve_from_own_config::resolve_from_own_config;
use super::resolve_relative_import::resolve_relative_import;
use crate::resolve::context::ResolutionContext;
use crate::resolve::project_config::ProjectConfig;
use crate::shared::Language;

/// The project-relative file `import_path`, written in `from_file`, names; `None` for a package from outside the
/// project and for a specifier no file answers. A specifier that looks like a package may still name a file through
/// the importing app's own config (`baseUrl`, a catch-all `paths`). Relative specifiers are read from the importing
/// file's folder; the rest through aliases, workspace packages and conventions.
///
/// Only the ES-module family (TypeScript, JavaScript, TSX, JSX, ArkTS, Svelte, Vue, Astro) is resolved here; every
/// other language returns `None` until its resolver is ported. Not cached: `JsImportResolver` memoizes it.
pub fn resolve_import_path(
    import_path: &str,
    from_file: &str,
    language: Language,
    ctx: &dyn ResolutionContext,
    cfg: &ProjectConfig,
) -> Option<String> {
    if !is_esm_language(language) {
        return None;
    }
    if is_external_import(import_path, language, ctx, cfg, Some(from_file)) {
        return resolve_from_own_config(import_path, from_file, language, ctx, cfg);
    }
    if import_path.starts_with('.') {
        return resolve_relative_import(import_path, from_file, language, ctx);
    }
    resolve_aliased_import(import_path, from_file, language, ctx, cfg)
}
