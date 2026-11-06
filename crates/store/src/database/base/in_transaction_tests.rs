//! `in_transaction`: an error rolls the whole transaction back.

use crate::database::base::in_transaction::in_transaction;
use crate::database::test_store::node;
use crate::database::test_store::writer;
use crate::database::StoreError;
use crate::row::node_to_columns;
use crate::row::storage_values;

#[test]
fn an_error_rolls_back_every_write_of_the_transaction() {
    let (_dir, store) = writer("tx-rollback");
    let rows = store.rows();
    let rows = rows.as_ref();
    let result: Result<(), StoreError> = in_transaction(
        rows,
        || {
            let values =
                storage_values(node_to_columns(&node("x", "x", "x.ts", 1)).expect("encodes"));
            let mut values = values;
            values.insert(
                "name_lower".into(),
                persistence_kit::TypedValue::Text("x".into()),
            );
            rows.insert("nodes", values).map_err(StoreError::Kit)?;
            Err(StoreError::ReadOnly)
        },
        || {},
    );
    assert!(matches!(result, Err(StoreError::ReadOnly)));
    assert_eq!(store.counts().expect("counts").nodes, 0);
}

#[test]
fn success_commits_and_returns_the_value() {
    let (_dir, store) = writer("tx-commit");
    let mut hook_called = false;
    let value =
        in_transaction(store.rows().as_ref(), || Ok(7), || hook_called = true).expect("commit");
    assert_eq!(value, 7);
    assert!(!hook_called, "only a failed commit calls the hook");
}
