//! `JsImportResolver::module_member_through`: the member a dotted Python name reaches through one import mapping that
//! binds its receiver to a module file (fork `resolvePythonModuleMember`, import-resolver.ts:3724-3800 at 4fdda779).

use super::js_import_resolver::JsImportResolver;
use crate::context::ResolutionContext;
use crate::types::ImportMapping;
use crate::types::UnresolvedRef;
use ::shared::{EdgeKind, Language, Node, ReferenceKind};

impl JsImportResolver {
    /// The member `r` names through one mapping `imp`, when `imp` binds the receiver to a module file (:3724-3800).
    /// The module's dotted path joins the source with the EXPORTED name (`from pkg import mod as alias` is `pkg.mod`,
    /// #1626); a namespace import names the module by its source. A from-import whose package binds the name itself
    /// (`python_package_binds`, :3751) names no submodule.
    pub(super) fn module_member_through(
        &self,
        r: &UnresolvedRef,
        imp: &ImportMapping,
        receiver: &str,
        ctx: &dyn ResolutionContext,
    ) -> Option<Node> {
        // `import pkg.mod` binds `pkg` under a mapping named `mod`, so the reference spells the whole path out.
        let spelled_out = imp.is_namespace
            && imp.source.contains('.')
            && imp.source.rsplit('.').next() == Some(imp.local_name.as_str())
            && r.reference_name
                .strip_prefix(imp.source.as_str())
                .is_some_and(|after| after.starts_with('.'));
        if imp.local_name != receiver && !spelled_out {
            return None;
        }
        let module_name = if imp.exported_name == "*" { &imp.local_name } else { &imp.exported_name };
        let module_path = if imp.is_namespace {
            imp.source.clone()
        } else if imp.source.ends_with('.') {
            format!("{}{module_name}", imp.source)
        } else {
            format!("{}.{module_name}", imp.source)
        };
        let skip = if spelled_out { imp.source.len() } else { receiver.len() } + 1;
        let rest: Vec<&str> = r.reference_name[skip..].split('.').collect();
        if !imp.is_namespace && self.python_package_binds(imp, &r.file_path, ctx) {
            return None;
        }
        let path = self
            .resolve_path(ctx, &module_path, &r.file_path, Language::Python)
            .filter(|path| *path != r.file_path)?;
        if r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls) && rest.len() > 1 {
            return self.call_through_modules(r, ctx, module_path, path, &rest);
        }
        self.python_bound(ctx, &path, rest[0])
    }
}
