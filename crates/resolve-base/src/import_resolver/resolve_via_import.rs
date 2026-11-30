//! `JsImportResolver::resolve_via_import`: resolve a reference through its file's imports.

use std::collections::HashSet;

use super::export_want::ExportWant;
use super::file_node_of::file_node_of;
use super::is_cobol_copybook_ref::is_cobol_copybook_ref;
use super::js_import_resolver::JsImportResolver;
use super::jvm::resolve_java_imported_reference;
use super::resolve_cobol_copybook::resolve_cobol_copybook;
use super::resolve_static_member::resolve_static_member;
use crate::context::ResolutionContext;
use crate::import_path::is_esm_language;
use crate::types::ResolvedBy;
use crate::types::ResolvedRef;
use crate::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::ReferenceKind;

const CONFIDENCE: f64 = 0.9;

impl JsImportResolver {
    /// Resolves a reference of the ES-module family through the imports of its file; `None` for another language (C,
    /// C++ and COBOL only for an `imports` reference, and Python, Java and Kotlin, below) or a reference no import
    /// explains. A C or C++ `imports` reference (an `#include`) is answered by `resolve_c_include` alone, as a
    /// file-to-file link (import-resolver.ts:3207-3239). A COBOL `imports` reference (a `COPY` or `EXEC SQL INCLUDE`
    /// member) is answered by `resolve_cobol_copybook` alone, as a link to the copybook's file, or `None` for a member
    /// no indexed file holds (import-resolver.ts:3246-3262). A Python reference is answered by `resolve_python_import` alone: a module
    /// import to the module's file, a dotted name to the member of the module its receiver imports, a from-imported
    /// submodule to its file, and a from-imported name to the definition, through `.py` barrels. A Java or Kotlin
    /// reference is answered by `resolve_java_imported_reference` alone: a dotted name to the member of the type its
    /// receiver imports (import-resolver.ts:3333-3342).
    /// Otherwise, in the fork's order:
    /// 1. A module specifier (`import './polyfills'`, `require('./app')`) names a FILE, found as the runtime finds it:
    ///    extensions, `index` files, aliases.
    /// 2. A default or namespace import's binding name links to the module file.
    /// 3. A name an import binds (or the receiver of `Name.member`) resolves to the export it names, through re-export
    ///    chains; a member of a named class import resolves to the member.
    /// 4. A barrel's own `export { A } from './x'` resolves `A` through the module the statement names.
    pub fn resolve_via_import(
        &self,
        r: &UnresolvedRef,
        ctx: &dyn ResolutionContext,
    ) -> Option<ResolvedRef> {
        if matches!(r.language, Language::C | Language::Cpp)
            && r.reference_kind == ReferenceKind::Edge(EdgeKind::Imports)
        {
            return self.resolve_c_include(r, ctx);
        }
        if is_cobol_copybook_ref(r) {
            return resolve_cobol_copybook(r, ctx);
        }
        if r.language == Language::Python {
            return self.resolve_python_import(r, ctx);
        }
        if matches!(r.language, Language::Java | Language::Kotlin) {
            return resolve_java_imported_reference(r, &self.file_imports(ctx, &r.file_path, r.language), ctx);
        }
        if !is_esm_language(r.language) {
            return None;
        }
        if let Some(node) = self
            .js_module_file(r, ctx)
            .and_then(|file| file_node_of(&file, ctx))
        {
            return Some(ResolvedRef::new(
                r,
                &node.id,
                CONFIDENCE,
                ResolvedBy::Import,
            ));
        }
        let imports = self.file_imports(ctx, &r.file_path, r.language);
        if imports.is_empty() && ctx.read_file(&r.file_path).is_none_or(|s| s.is_empty()) {
            return None;
        }
        if let Some(module) = self.resolve_module_import_to_file(r, ctx) {
            return Some(module);
        }
        for imp in imports.iter() {
            let through_member = r
                .reference_name
                .strip_prefix(imp.local_name.as_str())
                .is_some_and(|rest| rest.starts_with('.'));
            if imp.local_name != r.reference_name && !through_member {
                continue;
            }
            let Some(path) = self.resolve_path(ctx, &imp.source, &r.file_path, r.language) else {
                continue;
            };
            let member_name = imp.is_namespace.then(|| {
                r.reference_name
                    .replacen(&format!("{}.", imp.local_name), "", 1)
            });
            let want = ExportWant {
                is_default: imp.is_default,
                is_namespace: imp.is_namespace,
                exported_name: if imp.is_default {
                    "default".to_string()
                } else {
                    imp.exported_name.clone()
                },
                member_name,
            };
            let mut visited = HashSet::new();
            let Some(target) =
                self.find_exported_symbol(ctx, &path, &want, r.language, &mut visited, 0)
            else {
                continue;
            };
            // `Foo.bar()` on a NAMED class import: `Foo` resolved to the class; descend to the member, or the call
            // would link to the class and be promoted to an `instantiates` edge.
            if !imp.is_namespace && through_member {
                if let Some(member) = resolve_static_member(&target, r, &imp.local_name, ctx) {
                    return Some(ResolvedRef::new(
                        r,
                        &member.id,
                        CONFIDENCE,
                        ResolvedBy::Import,
                    ));
                }
            }
            return Some(ResolvedRef::new(
                r,
                &target.id,
                CONFIDENCE,
                ResolvedBy::Import,
            ));
        }
        self.resolve_barrel_re_export(r, ctx)
    }

    /// A barrel's own `export { A, B as C } from './x'` names `A` and `B` the way the module calls them and binds
    /// neither, so no import holds them. Each resolves through the module the statement names, as an import does;
    /// looked up by its name alone it would reach a namesake elsewhere in the project.
    fn resolve_barrel_re_export(
        &self,
        r: &UnresolvedRef,
        ctx: &dyn ResolutionContext,
    ) -> Option<ResolvedRef> {
        if r.reference_kind != ReferenceKind::Edge(EdgeKind::Imports) {
            return None;
        }
        let source = self.re_export_source(&r.reference_name, r, ctx)?;
        let path = self.resolve_path(ctx, &source, &r.file_path, r.language)?;
        let want = ExportWant {
            is_default: false,
            is_namespace: false,
            exported_name: r.reference_name.clone(),
            member_name: None,
        };
        let target =
            self.find_exported_symbol(ctx, &path, &want, r.language, &mut HashSet::new(), 0)?;
        Some(ResolvedRef::new(
            r,
            &target.id,
            CONFIDENCE,
            ResolvedBy::Import,
        ))
    }
}
