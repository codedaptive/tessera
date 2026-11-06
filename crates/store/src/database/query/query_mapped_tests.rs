//! `query_mapped`: rows are converted; a row that does not convert fails the call.

use std::collections::BTreeMap;

use persistence_kit::TypedValue;

use crate::store::database::query::query_mapped::query_mapped;
use crate::store::database::test_store::seeded;
use crate::store::database::StoreError;
use crate::store::row::node_from_row;

#[test]
fn converts_each_row() {
    let (_dir, store) = seeded("mapped-ok");
    let nodes = query_mapped(
        store.rows().as_ref(),
        "nodes",
        None,
        &[],
        None,
        node_from_row,
    )
    .expect("read");
    assert_eq!(nodes.len(), 3);
}

#[test]
fn a_row_that_does_not_convert_is_an_error() {
    let (_dir, store) = seeded("mapped-bad");
    let values = BTreeMap::from([("kind".to_string(), TypedValue::Text("gizmo".into()))]);
    let by_id = crate::store::database::query::text_eq::text_eq("nodes", "id", "a1");
    store
        .rows()
        .update("nodes", values, &by_id)
        .expect("corrupt a row");
    let read = query_mapped(
        store.rows().as_ref(),
        "nodes",
        None,
        &[],
        None,
        node_from_row,
    );
    assert!(matches!(read, Err(StoreError::Row(_))));
}
