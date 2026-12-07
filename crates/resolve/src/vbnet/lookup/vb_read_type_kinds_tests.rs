use ::shared::NodeKind;

use super::VB_READ_TYPE_KINDS;
use super::super::source::VB_TYPE_KINDS;

#[test]
fn zut_vb_read_type_kinds() {
    let mut expected = VB_TYPE_KINDS.to_vec();
    expected.push(NodeKind::Enum);
    assert_eq!(VB_READ_TYPE_KINDS.as_slice(), expected);
}
