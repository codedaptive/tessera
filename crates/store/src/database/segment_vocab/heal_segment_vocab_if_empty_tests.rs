mod integration {
    use crate::database::segment_vocab::test_vocab::{expected, rows, sample_nodes};
    use crate::database::test_store::{node, writer};
    use crate::database::{Store, StoreBatch};
    use rusqlite::Connection;

    #[test]
    fn zit_segment_vocab_heal_writer_rebuilds_and_is_idempotent() {
        let (_dir, store) = writer("segment-heal-writer");
        store.write_batch(&StoreBatch { nodes: &sample_nodes(), ..StoreBatch::default() }).unwrap();
        store.clear_name_segment_vocab().unwrap();
        assert!(store.heal_segment_vocab_if_empty().unwrap());
        assert_eq!(rows(store.path()), expected());
        assert!(store.heal_segment_vocab_if_empty().unwrap());
        assert_eq!(rows(store.path()), expected());
    }

    #[test]
    fn zit_segment_vocab_heal_nonempty_does_not_rebuild() {
        let (_dir, store) = writer("segment-heal-existing");
        store.write_batch(&StoreBatch { nodes: &[node("n", "userId", "a.ts", 1)], ..StoreBatch::default() }).unwrap();
        let raw = Connection::open(store.path()).unwrap();
        raw.execute("DELETE FROM name_segment_vocab WHERE segment='id'", []).unwrap();
        assert!(store.heal_segment_vocab_if_empty().unwrap());
        assert_eq!(rows(store.path()), [("user".into(), "userId".into())]);
    }

    #[test]
    fn zit_segment_vocab_heal_empty_graph_returns_false() {
        let (_dir, store) = writer("segment-heal-empty");
        assert!(!store.heal_segment_vocab_if_empty().unwrap());
        assert!(rows(store.path()).is_empty());
    }

    #[test]
    fn zit_segment_vocab_heal_reader_reopens_writer() {
        let (_dir, store) = writer("segment-heal-reader");
        store.write_batch(&StoreBatch { nodes: &sample_nodes(), ..StoreBatch::default() }).unwrap();
        store.clear_name_segment_vocab().unwrap();
        let path = store.path().to_path_buf();
        drop(store);
        let reader = Store::open_reader(&path).unwrap();
        assert!(reader.heal_segment_vocab_if_empty().unwrap());
        assert_eq!(rows(&path), expected());
    }

    #[test]
    fn zit_segment_vocab_heal_pages_and_deduplicates() {
        let (_dir, store) = writer("segment-heal-pages");
        let mut nodes: Vec<_> = (0..2500).map(|i| node(&format!("id{i}"), &format!("fnAlpha{i:04}"), "a.ts", 1)).collect();
        nodes.push(node("duplicate", "fnAlpha0001", "b.ts", 1));
        store.write_batch(&StoreBatch { nodes: &nodes, ..StoreBatch::default() }).unwrap();
        store.clear_name_segment_vocab().unwrap();
        assert!(store.heal_segment_vocab_if_empty().unwrap());
        let result = rows(store.path());
        assert_eq!(result.len(), 5000);
        assert!(result.contains(&("fn".into(), "fnAlpha0001".into())));
        assert!(result.contains(&("alpha0001".into(), "fnAlpha0001".into())));
        assert!(result.contains(&("alpha2499".into(), "fnAlpha2499".into())));
    }
}
