//! The indexed lexical owner of one family member, when present.
use ::shared::EdgeKind;
use ::shared::Node;
use ::graph::graph::reader::GraphReader;
use ::tool_support::project::IndexedProject;
pub(crate) fn container_of(project: &IndexedProject, node: &Node) -> Option<Node> {
    project
        .graph()
        .incoming_edges(&node.id, &[EdgeKind::Contains])
        .first()
        .and_then(|e| project.graph().node_by_id(&e.source))
}
