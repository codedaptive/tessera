use std::collections::BTreeMap;

use persistence_kit::TypedValue;
use shared::{Node, UnresolvedReference};
use crate::database::test_store::{file, node, reference, writer};
use crate::test_dir::TestDir;
use crate::{LayeredStore, ReferenceKey, ReferenceReads, ReferenceWrites, Store, StoreBatch, StoreError};

pub(super) struct Fixture {
    pub _dir: TestDir,
    pub layer: LayeredStore,
    pub oracle: Store,
    pub base_id: i64,
}

pub(super) fn fixture(label: &str) -> Fixture {
    let (dir, base) = writer(label);
    let oracle = Store::open_writer(&dir.join("oracle.db")).unwrap();
    let base_nodes = [node("b", "base", "b.ts", 1), node("old", "old", "a.ts", 1), node("gone", "gone", "d.ts", 1)];
    let refs = [
        reference("b", "pkg.keep", "b.ts"), reference("old", "pkg.hidden", "a.ts"),
        reference("gone", "pkg.tomb", "d.ts"), reference("b", "pkg.replace", "b.ts"),
        reference("b", "pkg.copied", "b.ts"), reference("b", "pkg.pending", "b.ts"),
        reference("ghost", "pkg.orphan", "ghost.ts"),
    ];
    base.write_batch(&StoreBatch { nodes: &base_nodes, references: &refs, files: &[file("a.ts", "old"), file("b.ts", "base"), file("d.ts", "gone")], ..Default::default() }).unwrap();
    let keys: Vec<_> = [0, 1, 2, 3, 6].iter().map(|&i| ReferenceKey::from(&refs[i])).collect();
    base.park_references_by_key(&keys).unwrap();
    let base_id = base.failed_references_from_nodes(&["b"], &[shared::ReferenceKind::Edge(shared::EdgeKind::Calls)]).unwrap()[0].row_id.unwrap();
    let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
    let mut replacement = refs[3].clone();
    replacement.candidates = Some(vec!["replacement".into()]);
    let overlay_refs = [replacement.clone(), reference("new", "pkg.new", "a.ts")];
    let new_node = node("new", "new", "a.ts", 1);
    layer.overlay.write_batch(&StoreBatch { nodes: &[new_node.clone()], references: &overlay_refs, files: &[file("a.ts", "new")], ..Default::default() }).unwrap();
    layer.overlay.park_references_by_key(&overlay_refs.iter().map(ReferenceKey::from).collect::<Vec<_>>()).unwrap();
    ReferenceWrites::park_references_by_key(&layer, &[ReferenceKey::from(&refs[4])]).unwrap();
    layer.overlay.write_transaction(|rows| {
        let text = |s: &str| TypedValue::Text(s.to_owned());
        rows.insert("path_tombstones", BTreeMap::from([("path".into(), text("d.ts"))])).map_err(StoreError::Kit)?;
        rows.insert("reference_overrides", BTreeMap::from([
            ("from_node_id".into(), text("b")), ("reference_name".into(), text("pkg.replace")),
            ("reference_kind".into(), text("calls")), ("line".into(), TypedValue::Int(1)), ("col".into(), TypedValue::Int(2)),
        ])).map_err(StoreError::Kit)?;
        Ok(())
    }).unwrap();
    // Base row order: the in-place rows (`replacement`, then `copied`) answer with their base rows' ids.
    let merged_refs = [refs[0].clone(), replacement, refs[4].clone(), refs[5].clone(), refs[6].clone(), overlay_refs[1].clone()];
    oracle.write_batch(&StoreBatch { nodes: &[base_nodes[0].clone(), new_node], references: &merged_refs, files: &[file("b.ts", "base"), file("a.ts", "new")], ..Default::default() }).unwrap();
    let keys: Vec<_> = [0, 1, 2, 4, 5].iter().map(|&i| ReferenceKey::from(&merged_refs[i])).collect();
    oracle.park_references_by_key(&keys).unwrap();
    Fixture { _dir: dir, layer, oracle, base_id }
}

fn without_ids(mut rows: Vec<(UnresolvedReference, Node)>) -> Vec<(UnresolvedReference, Node)> {
    for (row, _) in &mut rows { row.row_id = None; }
    rows
}

mod integration {
    use super::*;

    #[test]
    fn zit_failed_named_matches_merged_view_and_pairs_base_nodes() {
        let f = fixture("failed-named-merged");
        let tails = ["replace", "orphan", "hidden", "tomb", "pending", "new", "keep", "copied", "keep", "unknown"];
        let rows = ReferenceReads::failed_references_named(&f.layer, &tails).unwrap();
        let expected = ReferenceReads::failed_references_named(&f.oracle, &tails).unwrap();
        assert_eq!(rows.iter().map(|(r, n)| (r.reference_name.as_str(), n.id.as_str())).collect::<Vec<_>>(), [("pkg.copied", "b"), ("pkg.keep", "b"), ("pkg.new", "new"), ("pkg.replace", "b")]);
        assert_eq!(rows[1].0.row_id, Some(f.base_id));
        assert!(rows[2].0.row_id.unwrap() >= (1_i64 << 40));
        assert_eq!(without_ids(rows), without_ids(expected));
        assert!(ReferenceReads::failed_references_named(&f.layer, &[]).unwrap().is_empty());
        assert!(ReferenceReads::failed_references_named(&f.layer, &["unknown"]).unwrap().is_empty());
    }
}
