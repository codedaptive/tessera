//! The cfscript branch of the fork's `extractInheritance` (tree-sitter.ts:8354-8380).

use super::strip_quotes;
use ::extract_base::tree_sitter::ExtractorContext;
use ::shared::EdgeKind;
use ::tree_sitter::Node;

/// `component extends="Base" implements="IFoo,IBar" { … }`: its attributes are generic `label=value` pairs, not a
/// dedicated clause, so they are told apart by the label (any case). `extends` names one component and
/// `implements` a comma-separated list; each name, trimmed and non-empty, is a reference from the current scope
/// (the component) at the value's position.
pub(crate) fn component_inheritance(node: Node, ctx: &mut ExtractorContext) {
    if node.kind() != "component" {
        return;
    }
    let source = ctx.source;
    let mut cursor = node.walk();
    let attributes: Vec<Node> = node.named_children(&mut cursor).filter(|c| c.kind() == "component_attribute").collect();
    for attribute in attributes {
        let mut cursor = attribute.walk();
        let parts: Vec<Node> = attribute.named_children(&mut cursor).collect();
        let label = parts.iter().find(|c| c.kind() == "identifier");
        let value = parts.iter().find(|c| c.kind() != "identifier");
        let (Some(label), Some(value)) = (label, value) else {
            continue;
        };
        let kind = match source[label.byte_range()].to_lowercase().as_str() {
            "extends" => EdgeKind::Extends,
            "implements" => EdgeKind::Implements,
            _ => continue,
        };
        let text = strip_quotes(&source[value.byte_range()]);
        let names: Vec<&str> = match kind {
            EdgeKind::Implements => text.split(',').map(str::trim).collect(),
            _ => vec![text.trim()],
        };
        for name in names.into_iter().filter(|n| !n.is_empty()) {
            ctx.add_ref(name.to_string(), kind, *value);
        }
    }
}
