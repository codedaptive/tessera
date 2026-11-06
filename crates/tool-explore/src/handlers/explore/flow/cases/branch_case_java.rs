use super::{branch_case_grandparent, branch_case_label, branch_condition_text, BranchGuard};
use tree_sitter::Node;

pub(crate) fn branch_case_java(
    parent: Node<'_>,
    child: Node<'_>,
    source: &str,
) -> Option<BranchGuard> {
    if child.kind() == "switch_label" {
        return None;
    }
    let mut cursor = parent.walk();
    let labels = parent
        .named_children(&mut cursor)
        .filter(|n| n.kind() == "switch_label")
        .map(|n| {
            let mut walk = n.walk();
            n.named_children(&mut walk)
                .map(|v| branch_condition_text(Some(v), source))
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(", ")
        })
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>();
    branch_case_label(
        branch_case_grandparent(parent).and_then(|n| n.child_by_field_name("condition")),
        labels.join(", "),
        labels.is_empty(),
        false,
        "default",
        source,
    )
}
