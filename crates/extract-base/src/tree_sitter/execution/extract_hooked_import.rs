//! An import a language hook handled (f2b04c92 tree-sitter.ts:4775-4835).

use super::super::{ExtractorContext, ImportInfo, NodeExtra};
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// The hook's import node and, unless the hook owns it, the module reference; then each imported binding is
    /// linked to its definition so an imported symbol used only in a non-call position still records a dependency:
    /// TS/JS bindings, Python `from` names, Rust `use` paths, PHP `use` names and Ruby `require` files.
    pub(crate) fn extract_hooked_import(&mut self, node: Node, info: ImportInfo) {
        self.create_node(
            NodeKind::Import,
            &info.module_name,
            node,
            NodeExtra {
                signature: Some(info.signature),
                ..NodeExtra::default()
            },
        );
        if self.node_stack.last().is_none_or(|id| id.is_empty()) {
            return;
        }
        if !info.handled_refs && !info.module_name.is_empty() {
            self.add_ref(info.module_name, EdgeKind::Imports, node);
        }
        match (self.extractor.language(), node.kind()) {
            (
                Language::Typescript
                | Language::Tsx
                | Language::Javascript
                | Language::Jsx
                | Language::Arkts,
                _,
            ) => self.emit_import_binding_refs(node),
            (Language::Python, "import_from_statement") => self.emit_py_from_import_refs(node),
            (Language::Rust, "use_declaration") => self.emit_rust_use_binding_refs(node),
            (Language::Php, "namespace_use_declaration") => self.emit_php_use_refs(node),
            (Language::Ruby, "call") => self.emit_ruby_require_refs(node),
            _ => {}
        }
    }
}
