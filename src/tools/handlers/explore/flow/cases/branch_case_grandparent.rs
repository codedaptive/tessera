use tree_sitter::Node;

pub(crate) fn branch_case_grandparent<'a>(node: Node<'a>) -> Option<Node<'a>> {
    node.parent()?.parent()
}
