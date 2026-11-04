use super::{branch_case_grandparent, branch_case_label, branch_condition_text, BranchGuard};
use tree_sitter::Node;

pub(crate) fn branch_case_csharp_section(
    parent: Node<'_>,
    child: Node<'_>,
    source: &str,
) -> Option<BranchGuard> {
    let is_label =
        |n: Node<'_>| n.kind().ends_with("pattern") || n.kind().ends_with("switch_label");
    if is_label(child) {
        return None;
    }
    let mut cursor = parent.walk();
    let value = parent
        .named_children(&mut cursor)
        .filter(|n| is_label(*n))
        .map(|n| branch_condition_text(Some(n), source))
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(", ");
    let default = value.is_empty();
    branch_case_label(
        branch_case_grandparent(parent).and_then(|n| n.child_by_field_name("value")),
        value,
        default,
        false,
        "default",
        source,
    )
}
