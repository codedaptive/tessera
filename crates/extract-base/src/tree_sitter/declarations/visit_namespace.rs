//! Named C++ namespace blocks and C# block namespaces scope only their own body (f2b04c92 tree-sitter.ts:1617-1656).

use crate::tree_sitter::ExtractorContext;
use crate::tree_sitter::NodeExtra;
use ::shared::Language;
use ::shared::NodeKind;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// True when `node` was a named namespace whose body this walked. An anonymous C++ namespace is left to the
    /// generic walk, so its contents stay bare as call sites spell them.
    pub(crate) fn visit_namespace(&mut self, node: Node) -> bool {
        match (self.extractor.language(), node.kind()) {
            (Language::Cpp, "namespace_definition") => self.visit_cpp_namespace(node),
            (Language::Csharp, "namespace_declaration") => self.visit_csharp_namespace(node),
            _ => false,
        }
    }

    /// The name prefixes qualified names while the body is walked; no node is minted.
    fn visit_cpp_namespace(&mut self, node: Node) -> bool {
        let Some(name) = node
            .child_by_field_name("name")
            .map(|n| self.walk_source().node_text(n).to_string())
            .filter(|n| !n.is_empty())
        else {
            return false;
        };
        self.namespace_prefix.push(name);
        self.visit_named_children(node);
        self.namespace_prefix.pop();
        true
    }

    /// A namespace written inside another is `Outer.Inner` and takes the outer one's place on the scope.
    fn visit_csharp_namespace(&mut self, node: Node) -> bool {
        let Some(name) = self.extractor.hooks().extract_package(node, &self.walk_source()) else {
            return false;
        };
        let outer = self.node_stack.last().and_then(|top| {
            self.result
                .nodes
                .iter()
                .find(|n| n.id == *top && n.kind == NodeKind::Namespace)
                .map(|n| (n.id.clone(), n.name.clone()))
        });
        if outer.is_some() {
            self.node_stack.pop();
        }
        let full = outer
            .as_ref()
            .map_or_else(|| name.clone(), |(_, outer)| format!("{outer}.{name}"));
        let created = self.create_node(NodeKind::Namespace, &full, node, NodeExtra::default());
        if let Some(index) = created {
            self.node_stack.push(self.result.nodes[index].id.clone());
        }
        self.visit_named_children(node);
        if created.is_some() {
            self.node_stack.pop();
        }
        if let Some((id, _)) = outer {
            self.node_stack.push(id);
        }
        true
    }
}
