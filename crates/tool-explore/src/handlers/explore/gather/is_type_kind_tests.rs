use super::*;
use crate::shared::NodeKind;
#[test]
fn shape_declarations_are_types_but_functions_and_enum_members_are_not() {
    assert!(is_type_kind(NodeKind::Protocol));
    assert!(is_type_kind(NodeKind::Union));
    assert!(!is_type_kind(NodeKind::Function));
    assert!(!is_type_kind(NodeKind::EnumMember));
}
