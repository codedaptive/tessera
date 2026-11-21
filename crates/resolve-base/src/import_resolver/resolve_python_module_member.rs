//! `JsImportResolver::resolve_python_module_member`: a dotted Python name whose receiver is an imported module (fork
//! `resolvePythonModuleMember`, import-resolver.ts:3698-3803 at 4fdda779).

use super::js_import_resolver::JsImportResolver;
use crate::context::ResolutionContext;
use crate::python::python_function_module_alias;
use crate::types::ImportMapping;
use crate::types::ResolvedBy;
use crate::types::ResolvedRef;
use crate::types::UnresolvedRef;
use ::shared::Language;

impl JsImportResolver {
    /// Resolves `receiver.member…` when the receiver names a module (a file), not a symbol: `certs.where()` after
    /// `from . import certs`, `mod.func()` after `import mod` or `from pkg import mod`, `pkg.mod.func()` after
    /// `import pkg.mod`. An `import a.b as receiver` inside the calling function decides alone (:3710-3721);
    /// otherwise the first of `imports` that binds the receiver to a module file holding the member wins
    /// (:3723-3801). `None` when no module file is found, so attribute access on an imported value (`helper.attr`
    /// where `helper` is a function) is no edge here.
    pub(super) fn resolve_python_module_member(
        &self,
        r: &UnresolvedRef,
        imports: &[ImportMapping],
        ctx: &dyn ResolutionContext,
    ) -> Option<ResolvedRef> {
        let (receiver, tail) = r.reference_name.split_once('.')?;
        let member = tail.split('.').next().unwrap_or_default();
        if receiver.is_empty() || member.is_empty() {
            return None;
        }
        let target = match python_function_module_alias(receiver, r, ctx) {
            Some(module) => {
                let path = self
                    .resolve_path(ctx, &module, &r.file_path, Language::Python)
                    .filter(|path| *path != r.file_path)?;
                self.python_bound(ctx, &path, member)?
            }
            None => imports
                .iter()
                .find_map(|imp| self.module_member_through(r, imp, receiver, ctx))?,
        };
        Some(ResolvedRef::new(r, &target.id, 0.85, ResolvedBy::Import))
    }
}
