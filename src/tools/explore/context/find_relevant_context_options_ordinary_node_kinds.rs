//! Default ordinary retrieval excludes low-information kinds; special channels inspect the original option.

use super::FindRelevantContextOptions;
use crate::shared::NodeKind;

impl FindRelevantContextOptions {
    pub(super) fn ordinary_node_kinds(&self) -> &[NodeKind] {
        self.node_kinds.as_deref().unwrap_or(&[
            NodeKind::Function,
            NodeKind::Method,
            NodeKind::Class,
            NodeKind::Interface,
            NodeKind::TypeAlias,
            NodeKind::Struct,
            NodeKind::Union,
            NodeKind::Trait,
            NodeKind::Component,
            NodeKind::Route,
            NodeKind::Variable,
            NodeKind::Constant,
            NodeKind::Enum,
            NodeKind::Module,
            NodeKind::Namespace,
        ])
    }
}
