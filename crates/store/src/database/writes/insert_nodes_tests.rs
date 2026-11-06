//! `insert_nodes`: counts and the replace path, below `write_batch`.

use crate::database::base::in_transaction::in_transaction;
use crate::database::test_store::node;
use crate::database::test_store::writer;
use crate::database::writes::batch_report::BatchReport;
use crate::database::writes::insert_nodes::insert_nodes;

#[test]
fn inserting_an_existing_id_replaces_it() {
    let (_dir, store) = writer("insert-nodes");
    let rows = store.rows();
    let rows = rows.as_ref();
    let mut report = BatchReport::default();
    in_transaction(
        rows,
        || insert_nodes(rows, &[node("n", "one", "n.ts", 1)], &mut report),
        || {},
    )
    .expect("first");
    in_transaction(
        rows,
        || insert_nodes(rows, &[node("n", "two", "n.ts", 1)], &mut report),
        || {},
    )
    .expect("second");
    assert_eq!(report.nodes, 2);
    assert_eq!(
        store.node_by_id("n").expect("read").map(|n| n.name),
        Some("two".into())
    );
}
