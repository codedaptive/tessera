//! `JsImportResolver::follow_re_exports`: the forwarding half of `find_exported_symbol`.

use std::collections::HashSet;

use super::export_want::ExportWant;
use super::js_import_resolver::JsImportResolver;
use super::python_star_allows::python_star_allows;
use crate::context::ResolutionContext;
use crate::types::ReExport;
use ::shared::Language;
use ::shared::Node;

impl JsImportResolver {
    /// What `file` forwards for `want`: a named `export { x as y } from` (to chase `y`, look for `x` in the module), a
    /// namespace member continuing through `export * as ns from`, then every `export * from` in turn. A wildcard into
    /// a `.py` module (`from .more import *`) forwards, for a want that is not a default, only the names its `__all__`
    /// lists, else its public ones (import-resolver.ts:4416-4417 at 4fdda779); as in the fork, the exported name is
    /// tested even for a namespace want. A named re-export of `default` is asked as a default export in every
    /// language, Python included, as the fork does (:4382);
    /// `zut_correct_python_default_renamed_reaches_the_def_named_default` holds the correct Python answer, ignored.
    pub(super) fn follow_re_exports(
        &self,
        ctx: &dyn ResolutionContext,
        file: &str,
        want: &ExportWant,
        language: Language,
        visited: &mut HashSet<String>,
        depth: usize,
    ) -> Option<Node> {
        let re_exports = self.file_re_exports(ctx, file, language);
        if re_exports.is_empty() {
            return None;
        }
        let member = want.member_name.as_deref().filter(|m| !m.is_empty());
        let target = match (want.is_default, want.is_namespace, member) {
            (true, _, _) => "default",
            (false, true, Some(member)) => member,
            _ => want.exported_name.as_str(),
        };
        // `export { foo as bar } from './x'`: to chase `bar`, look for `foo` in `./x`.
        for rex in re_exports.iter() {
            let ReExport::Named {
                exported_name,
                original_name,
                source,
            } = rex
            else {
                continue;
            };
            if exported_name != target {
                continue;
            }
            let Some(next) = self.resolve_path(ctx, source, file, language) else {
                continue;
            };
            // A `default` original is a default export in every language (fork :4382).
            let asked = ExportWant {
                is_default: original_name == "default",
                is_namespace: false,
                exported_name: original_name.clone(),
                member_name: None,
            };
            if let Some(chained) =
                self.find_exported_symbol(ctx, &next, &asked, language, visited, depth + 1)
            {
                return Some(chained);
            }
        }
        // `z.core.util.fn` through `export * as core from './core'`: the member continues in that module.
        if let (true, Some(member)) = (want.is_namespace, member) {
            if let Some((head, rest)) = member.split_once('.') {
                let through = re_exports
                    .iter()
                    .find(|r| matches!(r, ReExport::Namespace { exported_name, .. } if exported_name == head));
                if let Some(ReExport::Namespace { source, .. }) = through {
                    let next = self.resolve_path(ctx, source, file, language)?;
                    let asked = ExportWant {
                        is_default: want.is_default,
                        is_namespace: true,
                        exported_name: rest.split('.').next().unwrap_or("").to_string(),
                        member_name: Some(rest.to_string()),
                    };
                    return self.find_exported_symbol(
                        ctx,
                        &next,
                        &asked,
                        language,
                        visited,
                        depth + 1,
                    );
                }
            }
        }
        // `export * from './other'`: the barrel-of-barrels case, every forwarding source in turn.
        for rex in re_exports.iter() {
            let ReExport::Wildcard { source } = rex else {
                continue;
            };
            let Some(next) = self.resolve_path(ctx, source, file, language) else {
                continue;
            };
            if next.ends_with(".py")
                && !want.is_default
                && !python_star_allows(&next, &want.exported_name, ctx)
            {
                continue;
            }
            if let Some(chained) =
                self.find_exported_symbol(ctx, &next, want, language, visited, depth + 1)
            {
                return Some(chained);
            }
        }
        None
    }
}
