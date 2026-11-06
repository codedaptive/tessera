//! `value_counts`: one count per value; values with no rows are left out.

use ::shared::EdgeKind;
use crate::database::counts::value_counts::value_counts;
use crate::database::test_store::seeded;

#[test]
fn counts_each_value_that_has_rows() {
    let (_dir, store) = seeded("value-counts");
    let kinds = [EdgeKind::Contains, EdgeKind::Calls, EdgeKind::References];
    let counts = value_counts(
        store.rows().as_ref(),
        "edges",
        "kind",
        &kinds,
        EdgeKind::as_str,
    )
    .expect("count");
    assert_eq!(counts, [(EdgeKind::Calls, 3), (EdgeKind::References, 1)]);
}
