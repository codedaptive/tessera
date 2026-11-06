use super::{branch_case_grandparent, branch_case_label, branch_condition_text, BranchGuard};
use tree_sitter::Node;

pub(crate) fn branch_case_python(
    parent: Node<'_>,
    child: Node<'_>,
    source: &str,
) -> Option<BranchGuard> {
    if !parent
        .child_by_field_name("consequence")
        .is_some_and(|n| n.id() == child.id())
    {
        return None;
    }
    let mut cursor = parent.walk();
    let value = branch_condition_text(
        parent
            .named_children(&mut cursor)
            .find(|n| n.kind() == "case_pattern"),
        source,
    );
    let default = value == "_" || value.is_empty();
    branch_case_label(
        branch_case_grandparent(parent).and_then(|n| n.child_by_field_name("subject")),
        value,
        default,
        false,
        "default",
        source,
    )
}
