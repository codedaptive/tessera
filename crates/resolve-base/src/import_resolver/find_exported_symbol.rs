//! `JsImportResolver::find_exported_symbol`: the declaration a module exports, through re-export chains.

use std::collections::HashSet;

use super::cache_key::cache_key;
use super::common_js_default::CommonJsDefault;
use super::common_js_default_export::common_js_default_export;
use super::esm_default_export::esm_default_export;
use super::export_want::ExportWant;
use super::exported_by_name::exported_by_name;
use super::first_binding::first_binding;
use super::has_esm_default_export::has_esm_default_export;
use super::js_import_resolver::JsImportResolver;
use super::nodes_in_file_named::nodes_in_file_named;
use super::reexport_max_depth::REEXPORT_MAX_DEPTH;
use super::stated_default::StatedDefault;
use super::stated_default_export::stated_default_export;
use super::unstated_default_guess::unstated_default_guess;
use crate::resolve::context::ResolutionContext;
use crate::resolve::import_path::is_esm_language;
use crate::shared::{Language, Node};

impl JsImportResolver {
    /// Finds the export `want` names in `file`, following `export { x } from './other'` and `export * from './other'`
    /// until the original declaration. A cycle ends the chase. A top-level lookup is remembered: recursive steps carry a
    /// populated `visited` set, whose contents change the answer, so only a fresh lookup is cached.
    pub fn find_exported_symbol(
        &self,
        ctx: &dyn ResolutionContext,
        file: &str,
        want: &ExportWant,
        language: Language,
        visited: &mut HashSet<String>,
        depth: usize,
    ) -> Option<Node> {
        if depth > 0 || !visited.is_empty() {
            return self.walk_exports(ctx, file, want, language, visited, depth);
        }
        let rest = format!(
            "{}{}\0{}\0{}",
            u8::from(want.is_default),
            u8::from(want.is_namespace),
            want.exported_name,
            want.member_name.as_deref().unwrap_or("")
        );
        let key = cache_key(file, language, &rest);
        if let Some(hit) = self.symbols.borrow().get(&key) {
            return hit.clone();
        }
        let found = self.walk_exports(ctx, file, want, language, visited, depth);
        self.symbols.borrow_mut().insert(key, found.clone());
        found
    }

    fn walk_exports(
        &self,
        ctx: &dyn ResolutionContext,
        file: &str,
        want: &ExportWant,
        language: Language,
        visited: &mut HashSet<String>,
        depth: usize,
    ) -> Option<Node> {
        if depth > REEXPORT_MAX_DEPTH || !visited.insert(file.to_string()) {
            return None;
        }
        let member = want.member_name.as_deref().filter(|m| !m.is_empty());
        if want.is_default {
            // What the file's own `export default` statement exports beats any guess; an anonymous default is no node
            // at all, and no neighbour is it.
            match stated_default_export(file, ctx) {
                StatedDefault::Anonymous => return None,
                StatedDefault::Node(node) => return Some(node),
                StatedDefault::Unstated => {}
            }
            if let Some(direct) = unstated_default_guess(file, ctx) {
                return Some(direct);
            }
            match common_js_default_export(file, ctx) {
                Some(CommonJsDefault::Source(source)) => {
                    // `module.exports = require('./lib/express')` hands the module over: the answer is that module's.
                    if let Some(next) = self.resolve_path(ctx, &source, file, language) {
                        return self.find_exported_symbol(
                            ctx,
                            &next,
                            want,
                            language,
                            visited,
                            depth + 1,
                        );
                    }
                }
                Some(CommonJsDefault::Name(name)) => {
                    if let Some(bound) = first_binding(nodes_in_file_named(file, &name, ctx)) {
                        return Some(bound);
                    }
                }
                None => {}
            }
        } else if let (true, Some(member)) = (want.is_namespace, member) {
            if let Some(direct) = exported_by_name(file, member, ctx) {
                return Some(direct);
            }
        } else {
            if let Some(direct) = exported_by_name(file, &want.exported_name, ctx) {
                return Some(direct);
            }
            // `require('./x').default` reads the `default` property of module.exports. A module written as an ES
            // module sets it to its default export, which is no named export. Only in the module asked for: `export *
            // from` never forwards a default.
            if depth == 0
                && want.exported_name == "default"
                && is_esm_language(language)
                && has_esm_default_export(file, ctx)
            {
                if let Some(default) = esm_default_export(file, ctx) {
                    return Some(default);
                }
            }
        }
        self.follow_re_exports(ctx, file, want, language, visited, depth)
    }
}
