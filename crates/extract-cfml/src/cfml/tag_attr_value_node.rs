//! The fork's `tagAttrValueNode` (cfml-extractor.ts).

use super::CfmlExtractor;
use ::tree_sitter::Node;

impl CfmlExtractor<'_> {
    /// The `attribute_value` of attribute `name` (any case) among `tag`'s direct `cf_attribute` children and those
    /// in its `cf_tag_attributes`: `None` when the tag has no such attribute, `Some(None)` when its value is not plain
    /// text (empty, or a `#hash#` expression). With `whole_value`, also `Some(None)` when only part of the value is
    /// plain text (`template="#dir#/x.cfm"`). The first attribute of the name decides.
    pub(super) fn tag_attr_value_node<'t>(&self, tag: Node<'t>, name: &str, whole_value: bool) -> Option<Option<Node<'t>>> {
        let mut cursor = tag.walk();
        let attrs: Vec<Node<'t>> = tag
            .named_children(&mut cursor)
            .flat_map(|child| match child.kind() {
                "cf_attribute" => vec![child],
                "cf_tag_attributes" => named_children(child).into_iter().filter(|a| a.kind() == "cf_attribute").collect(),
                _ => Vec::new(),
            })
            .collect();
        let attr = attrs.into_iter().find(|attr| {
            named_children(*attr)
                .into_iter()
                .find(|c| c.kind() == "cf_attribute_name")
                .is_some_and(|n| self.source[n.byte_range()].to_lowercase() == name.to_lowercase())
        })?;
        // Values come quoted (`name="init"`) or bare (`name=init`, legal and common in older CFML).
        let wrapper = named_children(attr)
            .into_iter()
            .find(|c| matches!(c.kind(), "quoted_cf_attribute_value" | "cf_attribute_value"));
        if whole_value && wrapper.is_none_or(|w| w.named_child_count() != 1) {
            return Some(None);
        }
        Some(wrapper.and_then(|w| named_children(w).into_iter().find(|c| c.kind() == "attribute_value")))
    }
}

fn named_children(node: Node) -> Vec<Node> {
    let mut cursor = node.walk();
    node.named_children(&mut cursor).collect()
}
