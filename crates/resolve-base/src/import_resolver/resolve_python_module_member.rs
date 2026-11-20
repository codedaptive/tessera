//! `JsImportResolver::resolve_python_module_member`: a dotted Python name whose receiver is an imported module (fork
//! `resolvePythonModuleMember`, import-resolver.ts:3698-3800 at 4fdda779).

use std::collections::HashSet;

use super::export_want::ExportWant;
use super::js_import_resolver::JsImportResolver;
use crate::context::ResolutionContext;
use crate::python::python_function_module_alias;
use crate::types::ImportMapping;
use crate::types::ResolvedBy;
use crate::types::ResolvedRef;
use crate::types::UnresolvedRef;
use ::shared::{EdgeKind, Language, Node, NodeKind, ReferenceKind};

impl JsImportResolver {
    /// Resolves `receiver.member…` when the receiver names a module (a file), not a symbol: `certs.where()` after
    /// `from . import certs`, `mod.func()` after `import mod` or `from pkg import mod`, `pkg.mod.func()` after
    /// `import pkg.mod`. An `import a.b as receiver` inside the calling function decides alone (:3711-3721);
    /// otherwise the first of `imports` that binds the receiver to a module file holding the member wins
    /// (:3723-3796). `None` when no module file is found, so attribute access on an imported value (`helper.attr`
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

    /// The member `r` names through one mapping `imp`, when `imp` binds the receiver to a module file (:3724-3796).
    /// The module's dotted path joins the source with the EXPORTED name (`from pkg import mod as alias` is `pkg.mod`,
    /// #1626); a namespace import names the module by its source. A from-import whose package binds the name itself
    /// (`python_package_binds`, :3750) names no submodule.
    fn module_member_through(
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

    /// A call through a longer path (`utils.helpers.do_x()`, `mod.Klass.run()`, :3767-3792): descends while the next
    /// segment, spelled from the importer, is a module file; what is left must be a top-level function or class, or
    /// a class and one of its methods. Anything else is no edge, never the first segment's symbol.
    fn call_through_modules(
        &self,
        r: &UnresolvedRef,
        ctx: &dyn ResolutionContext,
        mut module_path: String,
        mut path: String,
        mut rest: &[&str],
    ) -> Option<Node> {
        while rest.len() > 1 {
            let next = format!("{module_path}.{}", rest[0]);
            let Some(sub) = self.resolve_path(ctx, &next, &r.file_path, Language::Python) else {
                break;
            };
            module_path = next;
            path = sub;
            rest = &rest[1..];
        }
        let head = self.python_bound(ctx, &path, rest[0]);
        match rest {
            [_] => head.filter(|h| matches!(h.kind, NodeKind::Function | NodeKind::Class)),
            [_, method] => {
                let class = head.filter(|h| h.kind == NodeKind::Class)?;
                let qualified = format!("{}::{method}", class.qualified_name);
                ctx.get_nodes_in_file(&class.file_path).into_iter().find(|n| {
                    n.kind == NodeKind::Method && n.name == *method && n.qualified_name == qualified
                })
            }
            _ => None,
        }
    }

    /// The symbol `name` as the module at `file` binds it (fork `bound`, :3755-3765): a module-level def, never a
    /// method or a nested def, or a name the module re-exports from elsewhere (`from .impl import foo` in a package
    /// `__init__.py`).
    fn python_bound(&self, ctx: &dyn ResolutionContext, file: &str, name: &str) -> Option<Node> {
        let want = &ExportWant {
            is_default: false,
            is_namespace: false,
            exported_name: name.to_string(),
            member_name: None,
        };
        self.find_exported_symbol(ctx, file, want, Language::Python, &mut HashSet::new(), 0)
    }
}
