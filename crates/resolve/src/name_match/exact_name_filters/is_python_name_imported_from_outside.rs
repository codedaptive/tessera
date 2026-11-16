//! `is_python_name_imported_from_outside`: whether a Python file takes a called name from a module outside the project.

use std::sync::PoisonError;

use super::super::ExactNameMemo;
use super::python_memo_from_imports;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_path::{build_python_module_index, resolve_python_module};
use ::resolve_base::types::UnresolvedRef;

/// Whether `r`'s file binds `r`'s name with `from X import name`, `X` absolute and not a project module (fork
/// `isPythonNameImportedFromOutside`/`isPythonProjectModule`, `name-matcher.ts:4911-4941`): `from django.shortcuts
/// import render` makes `render()` the package's. A relative `X` is the project's. A project module is one
/// `resolve_python_module` finds for `r`'s file, over the project's module index, which `memo.python` builds once and
/// keeps until `clear`; the file's imports and each (file, module) answer are kept there too. The file is read through
/// `memo`.
pub(crate) fn is_python_name_imported_from_outside(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> bool {
    let imports = python_memo_from_imports(&r.file_path, ctx, memo);
    let Some(module) = imports.get(&r.reference_name) else {
        return false;
    };
    if module.starts_with('.') {
        return false;
    }
    let key = (r.file_path.clone(), module.clone());
    let known = memo.python.project_modules.lock().unwrap_or_else(PoisonError::into_inner).get(&key).copied();
    let local = known.unwrap_or_else(|| {
        let mut index = memo.python.index.lock().unwrap_or_else(PoisonError::into_inner);
        let local =
            resolve_python_module(module, &r.file_path, index.get_or_insert_with(|| build_python_module_index(ctx)))
                .is_some();
        memo.python.project_modules.lock().unwrap_or_else(PoisonError::into_inner).insert(key, local);
        local
    });
    !local
}
