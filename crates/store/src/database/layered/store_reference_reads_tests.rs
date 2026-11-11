use ::shared::{EdgeKind, ReferenceKind};
use crate::database::test_store::{reference, seeded, writer};
use crate::{ReferenceReads, Store, StoreBatch};

#[test]
fn references_from_selects_node_and_kind() {
    let (_dir, store) = seeded("layer-references-from");
    let calls = [ReferenceKind::Edge(EdgeKind::Calls)];
    let found = <Store as ReferenceReads>::references_from(&store, "a1", &calls).unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].reference_name, "store.get");
    assert!(<Store as ReferenceReads>::references_from(&store, "missing", &calls).unwrap().is_empty());
    assert!(<Store as ReferenceReads>::references_from(&store, "a1", &[ReferenceKind::FunctionRef]).unwrap().is_empty());
}

#[test]
fn pending_references_after_pages_and_filters_prerequisites() {
    let (_dir, store) = writer("layer-pending");
    let mut import = reference("a", "./b", "a.ts");
    import.reference_kind = ReferenceKind::Edge(EdgeKind::Imports);
    let references = [reference("a", "x", "a.ts"), import, reference("a", "y", "a.ts")];
    store.write_batch(&StoreBatch { references: &references, ..Default::default() }).unwrap();
    let first = <Store as ReferenceReads>::pending_references_after(&store, 0, 2, None).unwrap();
    assert_eq!(first.iter().map(|r| r.reference_name.as_str()).collect::<Vec<_>>(), ["x", "./b"]);
    let after = first[1].row_id.unwrap();
    let rest = <Store as ReferenceReads>::pending_references_after(&store, after, 10, None).unwrap();
    assert_eq!(rest.iter().map(|r| r.reference_name.as_str()).collect::<Vec<_>>(), ["y"]);
    let prerequisites = <Store as ReferenceReads>::pending_references_after(&store, 0, 10, Some(true)).unwrap();
    assert_eq!(prerequisites.iter().map(|r| r.reference_name.as_str()).collect::<Vec<_>>(), ["./b"]);
    assert!(<Store as ReferenceReads>::pending_references_after(&store, i64::MAX, 10, None).unwrap().is_empty());
}
