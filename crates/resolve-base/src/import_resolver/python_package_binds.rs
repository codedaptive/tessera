//! `JsImportResolver::python_package_binds`: whether a package's `__init__.py` binds what a from-import names (fork
//! `pythonPackageBinds`, import-resolver.ts:3814-3827 at 4fdda779).

use std::collections::HashSet;

use super::export_want::ExportWant;
use super::js_import_resolver::JsImportResolver;
use crate::context::ResolutionContext;
use crate::types::ImportMapping;
use ::shared::Language;

impl JsImportResolver {
    /// Whether `from P import N`, written in `from_file`, binds an attribute of package `P` rather than its submodule
    /// `P/N.py`: Python looks `N` up on the package first, so a def, a constant or a re-export of `N` in
    /// `P/__init__.py` wins over a submodule beside it. False for a namespace import, a `*`, a source that is no
    /// package `__init__.py`, or a package that does not export `N`. A package that re-exports a submodule under
    /// another name (`from . import real as certs`) is not seen as binding it, as in the fork;
    /// `zut_correct_python_submodule_renamed_by_the_package_reaches_it` holds the correct answer, ignored.
    pub(super) fn python_package_binds(
        &self,
        imp: &ImportMapping,
        from_file: &str,
        ctx: &dyn ResolutionContext,
    ) -> bool {
        if imp.is_namespace || imp.exported_name == "*" {
            return false;
        }
        let Some(package) = self.resolve_path(ctx, &imp.source, from_file, Language::Python) else {
            return false;
        };
        if package != "__init__.py" && !package.ends_with("/__init__.py") {
            return false;
        }
        let want = ExportWant {
            is_default: false,
            is_namespace: false,
            exported_name: imp.exported_name.clone(),
            member_name: None,
        };
        self.find_exported_symbol(
            ctx,
            &package,
            &want,
            Language::Python,
            &mut HashSet::new(),
            0,
        )
        .is_some()
    }
}
