//! `insert_edges`: the unique constraint folds repeats, coordinate-less ones included.

use super::batch_report::BatchReport;
use super::in_transaction::in_transaction;
use super::insert_edges::insert_edges;
use super::test_store::{edge, writer};
use crate::shared::EdgeKind;

#[test]
fn repeats_are_counted_as_duplicates() {
    let (_dir, store) = writer("insert-edges");
    let rows = store.rows();
    let rows = rows.as_ref();
    let edges = [
        edge("a", "b", EdgeKind::Calls, None),
        edge("a", "b", EdgeKind::Calls, None),
        edge("a", "b", EdgeKind::Calls, Some(1)),
        edge("a", "b", EdgeKind::Calls, Some(1)),
        edge("a", "b", EdgeKind::References, None),
    ];
    let mut report = BatchReport::default();
    in_transaction(rows, || insert_edges(rows, &edges, &mut report), || {}).expect("insert");
    assert_eq!((report.edges, report.duplicate_edges), (3, 2));
}
