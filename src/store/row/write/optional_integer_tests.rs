//! `optional_integer`.

use super::optional_integer;
use crate::store::row::SqlValue;

#[test]
fn none_is_null_and_zero_is_kept() {
    assert_eq!(optional_integer(None::<u32>), SqlValue::Null);
    assert_eq!(optional_integer(Some(0u32)), SqlValue::Integer(0));
}
