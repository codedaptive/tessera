//! `parsed`.

use super::parsed;
use crate::shared::NodeKind;
use crate::store::row::{RowError, SqlValue};

#[test]
fn a_known_name_is_its_variant_and_an_unknown_one_is_an_error() {
    let row = vec![
        ("k", SqlValue::Text("method".into())),
        ("u", SqlValue::Text("gizmo".into())),
    ];
    assert_eq!(
        parsed::<NodeKind, _>(row.as_slice(), "k"),
        Ok(NodeKind::Method)
    );
    assert_eq!(
        parsed::<NodeKind, _>(row.as_slice(), "u"),
        Err(RowError::UnknownValue {
            column: "u",
            value: "gizmo".into()
        })
    );
}
