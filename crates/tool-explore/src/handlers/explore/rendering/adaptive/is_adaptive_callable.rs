//! Only functions, methods and components compete for full adaptive bodies; other kinds cannot earn a body independently.
use crate::shared::NodeKind;
pub(crate) fn is_adaptive_callable(kind: NodeKind) -> bool {
    matches!(
        kind,
        NodeKind::Function | NodeKind::Method | NodeKind::Component
    )
}
