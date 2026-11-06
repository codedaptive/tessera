use super::is_rust_module_item_kind::is_rust_module_item_kind;
use crate::shared::NodeKind;

#[test]
fn module_items_but_no_members() {
    assert!(is_rust_module_item_kind(NodeKind::TypeAlias));
    assert!(is_rust_module_item_kind(NodeKind::Function));
    assert!(!is_rust_module_item_kind(NodeKind::Method));
    assert!(!is_rust_module_item_kind(NodeKind::EnumMember));
}
