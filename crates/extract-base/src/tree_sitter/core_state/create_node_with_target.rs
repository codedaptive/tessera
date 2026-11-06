//! Common identity, span, metadata and containment for hook-created and default-dispatched symbols.

use crate::tree_sitter::ExtractedNodeIndex;
use crate::tree_sitter::ExtractorContext;
use crate::tree_sitter::NodeExtra;
use crate::markup::contains_edge;
use crate::markup::markup_node;
use crate::markup::now_ms;
use ::shared::NodeKind;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// Returns the index of the stored node so hooks can extend it without holding a mutable borrow across a walk.
    /// `value_target` false keeps the symbol out of the value-read targets but still records its reader extent:
    /// a local or path-owned object is not a file-level value (f2b04c92 tree-sitter.ts:3390-3430).
    pub(crate) fn create_node_with_target(
        &mut self,
        kind: NodeKind,
        name: &str,
        syntax: Node,
        extra: NodeExtra,
        value_target: bool,
    ) -> Option<ExtractedNodeIndex> {
        if name.is_empty() {
            return None;
        }
        let (line, column) = self.position(syntax.start_position().row, syntax.start_byte());
        let id = self
            .ids
            .generate(self.file_path, kind.as_str(), name, line, column);
        let mut node = markup_node(
            id,
            kind,
            name,
            extra
                .qualified_name
                .unwrap_or_else(|| self.build_qualified_name(name)),
            self.file_path,
            self.extractor.language(),
            now_ms(),
        );
        node.start_line = line;
        node.start_column = column;
        (node.end_line, node.end_column) =
            self.position(syntax.end_position().row, syntax.end_byte());
        if matches!(kind, NodeKind::Function | NodeKind::Method) {
            if let Some(body) = self
                .extractor
                .hooks()
                .resolve_body(syntax, self.extractor.body_field())
            {
                node.end_line = node
                    .end_line
                    .max(u32::try_from(body.end_position().row + 1).unwrap_or(u32::MAX));
            }
        }
        node.docstring = extra.docstring;
        node.signature = extra.signature;
        node.visibility = extra.visibility;
        node.is_exported = extra.is_exported;
        node.is_async = extra.is_async;
        node.is_static = extra.is_static;
        node.is_abstract = extra.is_abstract;
        node.decorators = extra.decorators;
        node.type_parameters = extra.type_parameters;
        node.return_type = extra.return_type;
        // Symbol-level modifiers append after the captured decorators, complete and in order
        // (f2b04c92 tree-sitter.ts:2096-2103).
        let modifiers = self.extractor.metadata().modifiers(syntax);
        if !modifiers.is_empty() {
            node.decorators
                .get_or_insert_with(Vec::new)
                .extend(modifiers);
        }
        if let Some(parent) = self.node_stack.last() {
            if matches!(kind, NodeKind::Struct | NodeKind::Union | NodeKind::Enum | NodeKind::Class) {
                self.type_parent_ids.insert(node.id.clone(), parent.clone());
            }
            self.result.edges.push(contains_edge(parent, &node.id));
        }
        let kept_target = (!value_target).then(|| self.dependencies.targets.get(name).cloned());
        self.capture_value_scope(kind, name, &node.id, syntax);
        match kept_target {
            Some(Some(target)) => {
                self.dependencies.targets.insert(name.into(), target);
            }
            Some(None) => {
                self.dependencies.targets.remove(name);
            }
            None => {}
        }
        self.result.nodes.push(node);
        Some(self.result.nodes.len() - 1)
    }
}
