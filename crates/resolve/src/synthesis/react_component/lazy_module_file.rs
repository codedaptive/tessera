//! `lazy_module_file`: the file a lazily loaded module is (4fdda779 frameworks/react.ts:473-482).

use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_path::resolve_import_path;
use ::resolve_base::project_config::ProjectConfig;
use ::shared::Language;

use super::script_language::script_language;

/// `spec` resolved from `from_file` by the extensions that file's own imports resolve with (`./MainLayout` is
/// `MainLayout/index.jsx` from a `.jsx` file), else by TypeScript's.
pub(super) fn lazy_module_file(
    spec: &str,
    from_file: &str,
    ctx: &dyn ResolutionContext,
    cfg: &ProjectConfig,
) -> Option<String> {
    let language = script_language(from_file);
    resolve_import_path(spec, from_file, language, ctx, cfg).or_else(|| {
        (language != Language::Typescript)
            .then(|| resolve_import_path(spec, from_file, Language::Typescript, ctx, cfg))
            .flatten()
    })
}
