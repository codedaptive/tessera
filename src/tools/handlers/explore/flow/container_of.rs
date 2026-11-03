//! The indexed lexical owner of one family member, when present.
use crate::shared::{Node,EdgeKind};
use crate::tools::{project::IndexedProject,graph::reader::GraphReader};
pub(crate) fn container_of(project:&IndexedProject,node:&Node)->Option<Node> {project.graph().incoming_edges(&node.id,&[EdgeKind::Contains]).first().and_then(|e|project.graph().node_by_id(&e.source))}
