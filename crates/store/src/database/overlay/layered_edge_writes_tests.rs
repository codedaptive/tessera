mod integration {
    use persistence_kit::TypedValue;
    use shared::EdgeKind;
    use crate::database::test_store::{edge, writer};
    use crate::{EdgeKey, EdgeWrites, IndexLayer, LayeredStore, StoreBatch};

    #[test]
    fn zit_deleting_base_edge_records_one_override_and_counts_only_visible_rows() {
        let (dir, base) = writer("write-edge-override");
        let value = edge("a", "b", EdgeKind::Calls, Some(7));
        base.write_batch(&StoreBatch { edges: &[value.clone()], ..Default::default() }).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        let key = EdgeKey::from(&value);
        let before = layer.content_revision().unwrap();
        assert_eq!(EdgeWrites::delete_edges_by_key(&layer, &[key.clone()]).unwrap(), 1);
        let changed = layer.content_revision().unwrap();
        assert!(changed > before);
        assert_eq!(EdgeWrites::delete_edges_by_key(&layer, &[key]).unwrap(), 0);
        assert_eq!(layer.content_revision().unwrap(), changed);
        let missing = EdgeKey::from(&edge("none", "b", EdgeKind::Calls, Some(7)));
        assert_eq!(EdgeWrites::delete_edges_by_key(&layer, &[missing]).unwrap(), 0);
        let rows = layer.overlay.rows().query_projected("edge_overrides", &["source", "target", "kind", "line", "col"], None, &[], None, None).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].get("source"), Some(&TypedValue::Text("a".into())));
        assert_eq!(rows[0].get("target"), Some(&TypedValue::Text("b".into())));
        assert_eq!(rows[0].get("kind"), Some(&TypedValue::Text("calls".into())));
        assert_eq!(rows[0].get("line"), Some(&TypedValue::Int(7)));
        assert_eq!(rows[0].get("col"), Some(&TypedValue::Int(-1)));
    }

    #[test]
    fn zit_edge_watermark_is_local_to_empty_overlay() {
        let (dir, base) = writer("write-edge-watermark");
        base.write_batch(&StoreBatch { edges: &[edge("a", "b", EdgeKind::Calls, Some(1))], ..Default::default() }).unwrap();
        assert!(base.max_edge_id().unwrap() > 0);
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        assert_eq!(EdgeWrites::max_edge_id(&layer).unwrap(), 0);
    }
}
