//! `JsImportResolver::call_through_modules`: a Python call through a dotted path of modules to a function, a class or
//! a class's method (fork `resolvePythonModuleMember`, import-resolver.ts:3767-3795 at 4fdda779).

use super::js_import_resolver::JsImportResolver;
use crate::context::ResolutionContext;
use crate::types::UnresolvedRef;
use ::shared::{Language, Node, NodeKind};

impl JsImportResolver {
    /// A call through a longer path (`utils.helpers.do_x()`, `mod.Klass.run()`, :3767-3795): descends while the next
    /// segment, spelled from the importer, is a module file; what is left must be a top-level function or class, or
    /// a class and one of its methods. Anything else is no edge, never the first segment's symbol.
    pub(super) fn call_through_modules(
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
}
