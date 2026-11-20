use shared::{Node, UnresolvedReference};
use super::layered_failed_references_named_tests::fixture;
use crate::database::test_store::{file, node, reference, writer};
use crate::{LayeredStore, ReferenceKey, StoreBatch};

fn without_ids(mut rows: Vec<(UnresolvedReference, Node)>) -> Vec<(UnresolvedReference, Node)> {
    for (row, _) in &mut rows { row.row_id = None; }
    rows
}

mod integration {
    use super::*;

    #[test]
    fn zit_layered_full_name_merges_and_hides_base_rows() {
        let f = fixture("layered-full-name-merged");
        let names = ["pkg.replace", "pkg.orphan", "pkg.hidden", "pkg.tomb", "pkg.pending", "pkg.new", "pkg.keep", "pkg.copied", "pkg.keep", "unknown"];
        let rows = f.layer.failed_references_with_full_name(&names).unwrap();
        let expected = f.oracle.failed_references_with_full_name(&names).unwrap();
        assert_eq!(rows.iter().map(|(r, n)| (r.reference_name.as_str(), n.id.as_str())).collect::<Vec<_>>(), [("pkg.copied", "b"), ("pkg.keep", "b"), ("pkg.new", "new"), ("pkg.replace", "b")]);
        assert_eq!(rows[1].0.row_id, Some(f.base_id));
        let overlay_id = f.layer.overlay.failed_references_by_full_name(&["pkg.new"]).unwrap()[0].row_id.unwrap();
        assert_eq!(rows[2].0.row_id, Some((1_i64 << 40) | overlay_id));
        assert_eq!(without_ids(rows), without_ids(expected));
        assert!(f.layer.failed_references_with_full_name(&[]).unwrap().is_empty());
    }

    #[test]
    fn zit_layered_full_name_pairs_base_reference_with_merged_node() {
        let (dir, base) = writer("layered-full-name-replaced-node");
        let row = reference("same", "doThing:with:", "base.ts");
        base.write_batch(&StoreBatch {
            nodes: &[node("same", "old", "base.ts", 1)],
            files: &[file("base.ts", "base")],
            references: &[row.clone()],
            ..Default::default()
        }).unwrap();
        assert_eq!(base.park_references_by_key(&[ReferenceKey::from(&row)]).unwrap(), 1);
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        layer.overlay.write_batch(&StoreBatch {
            nodes: &[node("same", "new", "other.ts", 9)],
            ..Default::default()
        }).unwrap();
        let rows = layer.failed_references_with_full_name(&["doThing:with:"]).unwrap();
        assert_eq!(rows.iter().map(|(r, n)| (r.reference_name.as_str(), n.id.as_str(), n.name.as_str(), n.file_path.as_str(), n.start_line)).collect::<Vec<_>>(), [("doThing:with:", "same", "new", "other.ts", 9)]);
    }

    #[test]
    fn zit_layered_full_name_known_limit_omits_base_row_with_overlay_only_node() {
        let (dir, base) = writer("layered-full-name-base-orphan");
        let row = reference("missing", "pkgs.foo.bar", "base.ts");
        base.write_batch(&StoreBatch { references: &[row.clone()], ..Default::default() }).unwrap();
        assert_eq!(base.park_references_by_key(&[ReferenceKey::from(&row)]).unwrap(), 1);
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        layer.overlay.write_batch(&StoreBatch {
            nodes: &[node("missing", "new", "other.ts", 1)],
            ..Default::default()
        }).unwrap();
        assert!(layer.failed_references_with_full_name(&["pkgs.foo.bar"]).unwrap().is_empty());
    }
}
