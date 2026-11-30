mod integration {
    use shared::EdgeKind;

    use crate::database::test_store::{edge, file, node, reference, writer};
    use crate::test_dir::TestDir;
    use crate::{LayeredStore, Store, StoreBatch, StoreError};

    fn base(label: &str) -> (TestDir, Store) {
        let (dir, base) = writer(label);
        let nodes = [node("a1", "alpha", "a.ts", 1), node("a2", "beta", "a.ts", 2)];
        let edges = [edge("a1", "a2", EdgeKind::Calls, Some(1))];
        let refs = [reference("a1", "missing", "a.ts")];
        base.write_batch(&StoreBatch {
            nodes: &nodes, edges: &edges, references: &refs, files: &[file("a.ts", "h1")],
        }).unwrap();
        (dir, base)
    }

    #[test]
    fn zit_handle_reads_merge() {
        let (dir, base) = base("handle-reads");
        let handle = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store();
        let nodes = [node("b1", "gamma", "b.ts", 1)];
        handle.write_batch(&StoreBatch { nodes: &nodes, files: &[file("b.ts", "hb")], ..Default::default() }).unwrap();
        assert_eq!(handle.file_by_path("a.ts").unwrap(), Some(file("a.ts", "h1")));
        assert_eq!(handle.file_by_path("b.ts").unwrap(), Some(file("b.ts", "hb")));
        assert_eq!(handle.all_files().unwrap(), [file("a.ts", "h1"), file("b.ts", "hb")]);
        assert_eq!(handle.nodes_by_name("alpha").unwrap(), [node("a1", "alpha", "a.ts", 1)]);
        assert_eq!(handle.nodes_by_name("gamma").unwrap(), nodes);
        assert_eq!(handle.nodes_by_file("a.ts").unwrap(), [node("a1", "alpha", "a.ts", 1), node("a2", "beta", "a.ts", 2)]);
        assert_eq!(handle.nodes_by_file("b.ts").unwrap(), nodes);
        assert_eq!(handle.edges_out("a1", &[]).unwrap(), [edge("a1", "a2", EdgeKind::Calls, Some(1))]);
    }

    #[test]
    fn zit_handle_edges_into_and_nodes_by_ids_read_the_merged_view() {
        let (dir, base) = writer("handle-reattach");
        let nodes = [node("a1", "alpha", "a.ts", 1), node("b1", "beta", "b.ts", 1)];
        let incoming = [edge("a1", "b1", EdgeKind::Calls, Some(3))];
        base.write_batch(&StoreBatch {
            nodes: &nodes, edges: &incoming, files: &[file("a.ts", "ha"), file("b.ts", "hb")], ..Default::default()
        }).unwrap();
        let handle = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store();
        assert_eq!(handle.edges_into(&["b1"], &[]).unwrap(), incoming);
        let mut found = handle.nodes_by_ids(&["a1", "b1", "none"]).unwrap();
        found.sort_by(|x, y| x.id.cmp(&y.id));
        assert_eq!(found, nodes);

        let moved = node("b1", "beta", "b.ts", 5);
        handle.replace_file_rows(&["b.ts"], &StoreBatch {
            nodes: &[moved.clone()], files: &[file("b.ts", "hb2")], ..Default::default()
        }).unwrap();
        assert!(handle.edges_into(&["b1"], &[]).unwrap().is_empty());
        let mut found = handle.nodes_by_ids(&["a1", "b1"]).unwrap();
        found.sort_by(|x, y| x.id.cmp(&y.id));
        assert_eq!(found, [node("a1", "alpha", "a.ts", 1), moved]);

        handle.write_batch(&StoreBatch { edges: &incoming, ..Default::default() }).unwrap();
        assert_eq!(handle.edges_into(&["b1"], &[]).unwrap(), incoming);
    }

    #[test]
    fn zit_handle_writes_land_only_in_overlay() {
        let (dir, base) = base("handle-writes");
        base.set_metadata("key", "base", 1).unwrap();
        base.clear_name_segment_vocab().unwrap();
        let base_path = base.path().to_path_buf();
        let overlay_path = dir.join("overlay.db");
        let handle = LayeredStore::create(&overlay_path, Box::new(base)).unwrap().into_store();
        assert!(handle.heal_segment_vocab_if_empty().unwrap());
        let healed = [("alpha".to_string(), "alpha".to_string()), ("beta".to_string(), "beta".to_string())];
        assert_eq!(handle.name_segment_vocab_after(None, 10).unwrap(), healed);
        handle.write_batch(&StoreBatch { nodes: &[node("b1", "gamma", "b.ts", 1)], files: &[file("b.ts", "hb")], ..Default::default() }).unwrap();
        handle.replace_file_rows(&["b.ts"], &StoreBatch { nodes: &[node("b2", "delta", "b.ts", 1)], files: &[file("b.ts", "hb2")], ..Default::default() }).unwrap();
        handle.delete_file_rows("a.ts").unwrap();
        handle.set_metadata("key", "overlay", 2).unwrap();
        handle.close().unwrap();

        let base = Store::open_reader(&base_path).unwrap();
        assert_eq!(base.all_files().unwrap(), [file("a.ts", "h1")]);
        assert_eq!(base.nodes_by_file("a.ts").unwrap(), [node("a1", "alpha", "a.ts", 1), node("a2", "beta", "a.ts", 2)]);
        assert_eq!(base.metadata("key").unwrap().as_deref(), Some("base"));
        assert!(base.name_segment_vocab_after(None, 10).unwrap().is_empty());
        drop(base);
        let handle = LayeredStore::open(&overlay_path, Box::new(Store::open_writer(&base_path).unwrap())).unwrap().into_store();
        assert_eq!(handle.all_files().unwrap(), [file("b.ts", "hb2")]);
        assert_eq!(handle.nodes_by_file("b.ts").unwrap(), [node("b2", "delta", "b.ts", 1)]);
        assert!(handle.nodes_by_file("a.ts").unwrap().is_empty());
        assert_eq!(handle.metadata("key").unwrap().as_deref(), Some("overlay"));
    }

    #[test]
    fn zit_handle_prune_keeps_names_the_merged_view_carries() {
        let (dir, base) = base("handle-prune");
        base.clear_name_segment_vocab().unwrap();
        let handle = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store();
        assert!(handle.heal_segment_vocab_if_empty().unwrap());
        handle.write_batch(&StoreBatch { nodes: &[node("b1", "gamma", "b.ts", 1)], files: &[file("b.ts", "hb")], ..Default::default() }).unwrap();
        handle.delete_file_rows("b.ts").unwrap();
        handle.prune_name_segment_vocab().unwrap();
        let kept = [("alpha".to_string(), "alpha".to_string()), ("beta".to_string(), "beta".to_string())];
        assert_eq!(handle.name_segment_vocab_after(None, 10).unwrap(), kept);
    }

    #[test]
    fn zit_same_hash_stat_row_keeps_base_rows() {
        for (label, hash, replace, expected_ids, expected_edges, expected_nodes) in [
            ("same", "h1", false, vec!["a1", "a2"], 1, 2),
            ("different", "h2", false, vec![], 0, 0),
            ("reshadow", "h1", true, vec!["new"], 0, 1),
        ] {
            let (dir, base) = base(label);
            let handle = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store();
            let mut stat = file("a.ts", hash);
            stat.size = 99;
            stat.modified_at = 100;
            stat.indexed_at = 101;
            handle.write_batch(&StoreBatch { files: &[stat.clone()], ..Default::default() }).unwrap();
            if replace {
                handle.replace_file_rows(&["a.ts"], &StoreBatch {
                    nodes: &[node("new", "newname", "a.ts", 1)], files: &[stat.clone()], ..Default::default()
                }).unwrap();
            }
            let ids: Vec<_> = handle.nodes_by_file("a.ts").unwrap().into_iter().map(|n| n.id).collect();
            assert_eq!(ids, expected_ids, "{label}");
            let edges = handle.edges_out("a1", &[]).unwrap();
            assert_eq!(edges.len(), expected_edges, "{label}");
            if label == "same" {
                assert_eq!(edges, [edge("a1", "a2", EdgeKind::Calls, Some(1))]);
            }
            let counts = handle.counts().unwrap();
            assert_eq!((counts.files, counts.nodes, counts.edges), (1, expected_nodes, expected_edges), "{label}");
            assert_eq!(handle.file_by_path("a.ts").unwrap(), Some(stat), "{label}");
        }
    }

    #[test]
    fn zit_handle_refuses_row_id_writes() {
        let (dir, base) = base("handle-row-ids");
        let base_path = base.path().to_path_buf();
        let handle = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store();
        let references = [reference("a1", "missing", "a.ts")];
        for name in [
            "replace_edges_with_references", "persist_resolve_batch", "park_references", "delete_edges_by_id",
            "delete_references_by_row_id", "resolution_edges_by_source_language", "resolution_edges_by_target_name",
        ] {
            let result = match name {
                "replace_edges_with_references" => handle.replace_edges_with_references(&[1], &references).map(|_| ()),
                "persist_resolve_batch" => handle.persist_resolve_batch(&[], &[1], &references).map(|_| ()),
                "park_references" => handle.park_references(&references).map(|_| ()),
                "delete_edges_by_id" => handle.delete_edges_by_id(&[1]).map(|_| ()),
                "delete_references_by_row_id" => handle.delete_references_by_row_id(&[1]).map(|_| ()),
                "resolution_edges_by_source_language" => {
                    handle.resolution_edges_by_source_language(shared::Language::Typescript).map(|_| ())
                }
                "resolution_edges_by_target_name" => handle.resolution_edges_by_target_name(&["beta"], 500, None).map(|_| ()),
                _ => unreachable!(),
            };
            assert!(matches!(result, Err(StoreError::RowIdOnOverlay { call }) if call == name), "{name}");
        }
        drop(handle);
        let base = Store::open_reader(&base_path).unwrap();
        let counts = base.counts().unwrap();
        assert_eq!((counts.edges, counts.pending_references), (1, 1));
        assert_eq!(base.edges_out("a1", &[]).unwrap(), [edge("a1", "a2", EdgeKind::Calls, Some(1))]);
    }

    #[test]
    fn zit_handle_metadata_overlay_wins() {
        let (dir, base) = base("handle-metadata");
        base.set_metadata("k1", "base1", 1).unwrap();
        base.set_metadata("k2", "base2", 1).unwrap();
        let base_path = base.path().to_path_buf();
        let handle = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store();
        assert_eq!(handle.metadata("k1").unwrap().as_deref(), Some("base1"));
        handle.set_metadata("k1", "over1", 2).unwrap();
        for (key, expected) in [("k1", Some("over1")), ("k2", Some("base2")), ("k3", None)] {
            assert_eq!(handle.metadata(key).unwrap().as_deref(), expected, "{key}");
        }
        drop(handle);
        assert_eq!(Store::open_reader(&base_path).unwrap().metadata("k1").unwrap().as_deref(), Some("base1"));
    }
}
