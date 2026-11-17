//! Whether a Python receiver names a module from outside the project.

use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::UnresolvedRef;
use ::shared::{Language, NodeKind};

use super::{
    is_python_project_module_any_root, python_binds_locally, python_global_bindings, python_import_keys,
    PythonBinding,
};

/// Whether `name`, read at `r`, is a module the file imports from outside the project (`import subprocess`, `import
/// numpy as np`) and rebinds neither at module scope nor in the calling function (fork
/// `isPythonOutsideModuleReceiver`, name-matcher.ts:4951-4954, and `isPythonOutsideModuleName`, :4961-4975, without
/// its memo). The name is ASCII word characters; the file imports it at least once (`python_import_keys`); every
/// module-scope binding of it (`python_global_bindings`) is an import, and no class or function of the file has that
/// name; every import is absolute and no project file is its module from any root
/// (`is_python_project_module_any_root`); and no function around `r` binds it other than by an import
/// (`python_binds_locally`). A call on it is that module's function, never a project method of the same name.
pub(crate) fn is_python_outside_module_receiver(name: &str, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> bool {
    r.language == Language::Python
        && is_outside_module_name(name, &r.file_path, ctx)
        && !python_binds_locally(name, r, ctx, false)
}

fn is_outside_module_name(name: &str, file_path: &str, ctx: &dyn ResolutionContext) -> bool {
    if name.is_empty() || !name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_') {
        return false;
    }
    let keys = python_import_keys(name, file_path, ctx);
    if keys.is_empty()
        || python_global_bindings(name, file_path, ctx)
            .iter()
            .any(|b| !matches!(b, PythonBinding::Import { .. }))
        || ctx
            .get_nodes_in_file(file_path)
            .iter()
            .any(|n| n.name == name && matches!(n.kind, NodeKind::Class | NodeKind::Function))
    {
        return false;
    }
    keys.iter().all(|key| {
        let module = key.split(':').next().unwrap_or(key);
        !module.starts_with('.') && !is_python_project_module_any_root(module, file_path, ctx)
    })
}
