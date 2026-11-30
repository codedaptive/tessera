//! `ReferenceResolver::clear_caches`.

use super::ReferenceResolver;
use crate::name_match::LuaMemo;
use ::resolve_base::import_resolver::JsImportResolver;

impl ReferenceResolver<'_> {
    /// Clear graph, file and framework memoization without refreshing detection or per-language framework selections,
    /// and replace the name matcher's import resolver with a fresh one, so the project configuration is read again (as
    /// the fork drops its config in initialize, index.ts:521-524, and resetModuleConfig, :3390-3397). Use `initialize`
    /// when changed files or graph data may change which frameworks detect.
    pub fn clear_caches(&mut self) {
        self.type_parameters.clear();
        self.cpp_templates.clear();
        self.cpp_usings.clear();
        self.cpp_bases.clear();
        self.c_macro_renames.clear();
        self.cpp_includers.clear();
        self.cpp_macros.clear();
        self.swift.clear();
        self.rust.clear();
        self.exact.clear();
        self.go.clear();
        self.pascal.clear();
        self.lua = LuaMemo::default();
        self.type_imports = JsImportResolver::new();
        for framework in self.frameworks.all() {
            framework.clear_caches();
        }
    }
}
