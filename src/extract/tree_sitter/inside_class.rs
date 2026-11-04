//! Only the current semantic owner classifies functions as members; a file or a namespace does not.

use super::ExtractorContext;
use crate::shared::NodeKind;

impl ExtractorContext<'_> {
    pub fn inside_class(&self) -> bool {
        self.node_stack
            .last()
            .and_then(|id| self.result.nodes.iter().find(|n| n.id == *id))
            .is_some_and(|n| {
                matches!(
                    n.kind,
                    NodeKind::Class
                        | NodeKind::Struct
                        | NodeKind::Union
                        | NodeKind::Interface
                        | NodeKind::Trait
                        | NodeKind::Enum
                        | NodeKind::Module
                        | NodeKind::EnumMember
                )
            })
    }
}
