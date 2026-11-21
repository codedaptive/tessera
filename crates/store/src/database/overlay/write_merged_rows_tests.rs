mod integration {
    use shared::EdgeKind;

    use super::super::write_merged_rows::write_merged_rows;
    use crate::database::test_store::{edge, file, node, writer};
    use crate::{LayeredStore, StoreBatch};

    fn layer(label: &str) -> (crate::test_dir::TestDir, LayeredStore) {
        let (dir, base) = writer(label);
        let nodes = [node("a", "alpha", "a.ts", 1), node("b", "beta", "b.ts", 1)];
        let edges = [edge("a", "b", EdgeKind::Calls, Some(1))];
        base.write_batch(&StoreBatch { nodes: &nodes, edges: &edges, files: &[file("a.ts", "a")], ..Default::default() })
            .unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        (dir, layer)
    }

    #[test]
    fn zit_an_edge_the_base_shows_is_a_duplicate_and_not_written() {
        let (_dir, layer) = layer("write-merged-duplicate");
        let shadow = layer.write_shadow().unwrap();
        let edges = [edge("a", "b", EdgeKind::Calls, Some(1)), edge("a", "b", EdgeKind::Calls, Some(2))];
        let batch = StoreBatch { edges: &edges, ..Default::default() };
        let report = layer.overlay.write_transaction(|rows| write_merged_rows(rows, &*layer.base, &shadow, &batch)).unwrap();
        assert_eq!((report.edges, report.duplicate_edges), (1, 1));
        assert_eq!(layer.overlay.edges_out("a", &[]).unwrap(), [edges[1].clone()]);
    }

    #[test]
    fn zit_an_edge_at_a_path_the_batch_shadows_is_written() {
        let (_dir, layer) = layer("write-merged-shadowed");
        let shadow = layer.write_shadow().unwrap();
        let nodes = [node("a", "alpha", "a.ts", 3)];
        let edges = [edge("a", "b", EdgeKind::Calls, Some(1))];
        let files = [file("a.ts", "new")];
        let batch = StoreBatch { nodes: &nodes, edges: &edges, files: &files, ..Default::default() };
        let report = layer.overlay.write_transaction(|rows| write_merged_rows(rows, &*layer.base, &shadow, &batch)).unwrap();
        assert_eq!((report.nodes, report.edges, report.duplicate_edges, report.files), (1, 1, 0, 1));
        assert_eq!(layer.overlay.edges_out("a", &[]).unwrap(), edges);
    }
}
