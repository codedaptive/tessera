use super::{branch_case_label, branch_condition_text, BranchGuard};
use tree_sitter::Node;

pub(crate) fn branch_case_swift(
    parent: Node<'_>,
    child: Node<'_>,
    source: &str,
) -> Option<BranchGuard> {
    let mut cursor = parent.walk();
    let pattern = parent
        .named_children(&mut cursor)
        .find(|n| n.kind() == "switch_pattern");
    if pattern.is_some_and(|n| n.id() == child.id()) {
        return None;
    }
    let mut walk = parent.walk();
    let default = parent
        .children(&mut walk)
        .any(|n| n.kind() == "default_keyword");
    branch_case_label(
        parent.parent().and_then(|n| n.child_by_field_name("expr")),
        branch_condition_text(pattern, source),
        default,
        false,
        "default",
        source,
    )
}
