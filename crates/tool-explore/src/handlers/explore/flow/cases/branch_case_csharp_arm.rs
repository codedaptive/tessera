use super::{branch_case_label, branch_condition_text, BranchGuard};
use tree_sitter::Node;

pub(crate) fn branch_case_csharp_arm(
    parent: Node<'_>,
    child: Node<'_>,
    source: &str,
) -> Option<BranchGuard> {
    if !parent
        .child_by_field_name("expression")
        .is_some_and(|n| n.id() == child.id())
    {
        return None;
    }
    let value = branch_condition_text(parent.child_by_field_name("pattern"), source);
    let default = value == "_" || value.is_empty();
    branch_case_label(
        parent.parent().and_then(|n| n.child_by_field_name("value")),
        value,
        default,
        false,
        "default",
        source,
    )
}
