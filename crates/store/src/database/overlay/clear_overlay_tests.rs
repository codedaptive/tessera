mod integration {
    use crate::database::test_store::seeded;
    use crate::LayeredStore;

    #[test]
    fn zit_segment_vocab_overlay_clear_removes_vocabulary() {
        let (dir, base) = crate::database::test_store::writer("segment-overlay-clear");
        let path = dir.join("overlay.db");
        let layer = crate::LayeredStore::create(&path, Box::new(base)).unwrap();
        let raw = rusqlite::Connection::open(&path).unwrap();
        raw.execute("INSERT INTO name_segment_vocab VALUES ('alpha', 'alpha')", []).unwrap();
        layer.clear_overlay().unwrap();
        let count: i64 = raw.query_row("SELECT count(*) FROM name_segment_vocab", [], |r| r.get(0)).unwrap();
        assert_eq!(count, 0);
    }

    #[test]
    fn zit_clear_removes_overlay_rows_and_the_pin() {
        let (dir, base) = seeded("overlay-clear");
        base.fill_search_counts().unwrap();
        let base_path = base.path().to_path_buf();
        let path = dir.join("overlay.db");
        let layer = LayeredStore::create(&path, Box::new(base)).unwrap();
        let raw = rusqlite::Connection::open(&path).unwrap();
        raw.execute("ATTACH DATABASE ?1 AS fixture", [base_path.to_str().unwrap()]).unwrap();
        for table in ["files", "nodes", "edges", "unresolved_refs", "search_lengths", "search_terms"] {
            raw.execute_batch(&format!("INSERT INTO {table} SELECT * FROM fixture.{table}" )).unwrap();
        }
        raw.execute_batch("INSERT INTO synthesis_inputs VALUES ('a.ts');
        INSERT INTO path_tombstones VALUES ('deleted.ts');
        INSERT INTO edge_overrides (source,target,kind) VALUES ('a1','b1','calls');
        INSERT INTO reference_overrides VALUES ('a1','name','calls',1,2);").unwrap();
        let tables = ["files", "nodes", "edges", "unresolved_refs", "search_lengths", "search_terms",
            "synthesis_inputs", "path_tombstones", "edge_overrides", "reference_overrides"];
        for table in tables {
            let count: i64 = raw.query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0)).unwrap();
            assert!(count > 0, "fixture {table}");
        }
        layer.clear_overlay().unwrap();
        assert_eq!(layer.base_pin().unwrap(), None);
        for table in tables {
            let count: i64 = raw.query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0)).unwrap();
            assert_eq!(count, 0, "{table}");
        }
    }
}
