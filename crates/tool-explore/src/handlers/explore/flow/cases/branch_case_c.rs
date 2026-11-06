use super::{branch_case_grandparent, branch_case_label, branch_condition_text, BranchGuard};
use tree_sitter::Node;

pub(crate) fn branch_case_c(
    parent: Node<'_>,
    child: Node<'_>,
    source: &str,
) -> Option<BranchGuard> {
    let value = parent.child_by_field_name("value");
    if value.is_some_and(|n| n.id() == child.id()) {
        return None;
    }
    branch_case_label(
        branch_case_grandparent(parent).and_then(|n| n.child_by_field_name("condition")),
        branch_condition_text(value, source),
        value.is_none(),
        false,
        "default",
        source,
    )
}
