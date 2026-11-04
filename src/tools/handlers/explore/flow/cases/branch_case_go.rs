use super::{branch_case_label, branch_condition_text, BranchGuard};
use tree_sitter::Node;

pub(crate) fn branch_case_go(
    parent: Node<'_>,
    child: Node<'_>,
    source: &str,
) -> Option<BranchGuard> {
    let value = parent
        .child_by_field_name("value")
        .or_else(|| parent.child_by_field_name("type"))
        .or_else(|| parent.child_by_field_name("communication"));
    if value.is_some_and(|n| n.id() == child.id()) {
        return None;
    }
    let subject = if parent.kind() == "communication_case" {
        None
    } else {
        parent.parent().and_then(|n| n.child_by_field_name("value"))
    };
    branch_case_label(
        subject,
        branch_condition_text(value, source),
        parent.kind() == "default_case",
        false,
        "default",
        source,
    )
}
