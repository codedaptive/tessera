use ::shared::NodeKind;

use super::VB_INSTANCE_READ_KINDS;
use super::super::VB_VALUE_KINDS;

#[test]
fn zut_vb_instance_read_kinds() {
    let mut expected = VB_VALUE_KINDS.to_vec();
    expected.push(NodeKind::Method);
    assert_eq!(VB_INSTANCE_READ_KINDS.as_slice(), expected);
}
