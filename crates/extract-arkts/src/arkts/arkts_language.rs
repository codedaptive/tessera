//! ArkTS's grammar and declaration mappings, fork 4fdda779 src/extraction/languages/arkts.ts:97-120. The struct and
//! call types are ArkTS's own; every other mapping is TypeScript's, forwarded, since a mapping left to the trait
//! default would drop TypeScript's.
//!
//! `unsafe`: the grammar is the vendored C build in `kernel-grammars` (tree-sitter-arkts 0.2.0, ABI 14), reached
//! only through its raw `extern "C"` language function, which `LanguageFn::from_raw` requires to be wrapped in
//! `unsafe`; the kernel loads its vendored grammars the same way (kernel/src/langs.rs).

use super::ArktsExtractor;
use ::extract_base::tree_sitter::{LanguageExtractor, LanguageHooks, MetadataHooks, WalkerOptions};
use ::shared::Language;

impl LanguageExtractor for ArktsExtractor {
    fn grammar(&self) -> ::tree_sitter::Language {
        unsafe { ::tree_sitter_language::LanguageFn::from_raw(::kernel_grammars::tree_sitter_arkts) }.into()
    }
    fn language(&self) -> Language {
        Language::Arkts
    }
    /// `@Component struct X { … }`: a struct whose members extract as class members (arkts.ts:105).
    fn struct_types(&self) -> &'static [&'static str] {
        &["struct_declaration"]
    }
    /// build()-DSL component instantiations and detached attribute chains are call sites (arkts.ts:118).
    fn call_types(&self) -> &'static [&'static str] {
        &["call_expression", "arkui_component_expression", "leading_dot_expression"]
    }
    fn function_types(&self) -> &'static [&'static str] {
        self.inner.function_types()
    }
    fn class_types(&self) -> &'static [&'static str] {
        self.inner.class_types()
    }
    fn method_types(&self) -> &'static [&'static str] {
        self.inner.method_types()
    }
    fn interface_types(&self) -> &'static [&'static str] {
        self.inner.interface_types()
    }
    fn union_types(&self) -> &'static [&'static str] {
        self.inner.union_types()
    }
    fn enum_types(&self) -> &'static [&'static str] {
        self.inner.enum_types()
    }
    fn enum_member_types(&self) -> &'static [&'static str] {
        self.inner.enum_member_types()
    }
    fn type_alias_types(&self) -> &'static [&'static str] {
        self.inner.type_alias_types()
    }
    fn field_types(&self) -> &'static [&'static str] {
        self.inner.field_types()
    }
    fn property_types(&self) -> &'static [&'static str] {
        self.inner.property_types()
    }
    fn variable_types(&self) -> &'static [&'static str] {
        self.inner.variable_types()
    }
    fn import_types(&self) -> &'static [&'static str] {
        self.inner.import_types()
    }
    fn instantiation_types(&self) -> &'static [&'static str] {
        self.inner.instantiation_types()
    }
    fn package_types(&self) -> &'static [&'static str] {
        self.inner.package_types()
    }
    fn name_field(&self) -> &'static str {
        self.inner.name_field()
    }
    fn body_field(&self) -> &'static str {
        self.inner.body_field()
    }
    fn params_field(&self) -> &'static str {
        self.inner.params_field()
    }
    fn return_field(&self) -> &'static str {
        self.inner.return_field()
    }
    fn options(&self) -> WalkerOptions {
        self.inner.options()
    }
    fn hooks(&self) -> &dyn LanguageHooks {
        self
    }
    fn metadata(&self) -> &dyn MetadataHooks {
        self
    }
}
