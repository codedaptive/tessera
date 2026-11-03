//! Interface signatures are members of a shape, not callable implementations.
use crate::shared::{Node,NodeKind,EdgeKind};
use crate::tools::{project::IndexedProject,graph::reader::GraphReader};
pub(crate) fn is_interface_owned_member(project:&IndexedProject,node:&Node)->bool {
 matches!(node.kind,NodeKind::Method|NodeKind::Property)&&project.graph().incoming_edges(&node.id,&[EdgeKind::Contains]).iter().any(|e|project.graph().node_by_id(&e.source).is_some_and(|n|n.kind==NodeKind::Interface))
}
