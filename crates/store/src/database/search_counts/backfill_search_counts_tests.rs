mod integration {
    use crate::database::test_store::{node, writer};
    use crate::StoreBatch;

    use super::super::backfill_search_counts::backfill_search_counts;

    #[test]
    fn zit_rebuilds_every_nodes_counts_and_clears_the_flag() {
        let (_dir, store) = writer("backfill-counts");
        let nodes = [node("a", "alpha", "x.ts", 1), node("b", "beta", "y.ts", 1)];
        store.write_batch(&StoreBatch { nodes: &nodes, ..Default::default() }).unwrap();
        let raw = rusqlite::Connection::open(store.path()).unwrap();
        raw.execute_batch("DELETE FROM search_terms; UPDATE search_lengths SET length = 99 WHERE node_id = 'a'; INSERT INTO search_lengths (node_id, file_path, length) VALUES ('ghost', 'g.ts', 7);").unwrap();
        store.set_metadata("search_counts_pending", "1", 0).unwrap();
        store.write_transaction(backfill_search_counts).unwrap();
        let mut lengths = raw.prepare("SELECT node_id, length FROM search_lengths ORDER BY node_id").unwrap();
        let rows = lengths.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))).unwrap().collect::<Result<Vec<_>, _>>().unwrap();
        // a: a, alpha, x, ts, alpha; b: b, beta, y, ts, beta. The ghost row is gone.
        assert_eq!(rows, [("a".into(), 5), ("b".into(), 5)]);
        let terms: i64 = raw.query_row("SELECT count(*) FROM search_terms", [], |r| r.get(0)).unwrap();
        assert_eq!(terms, 8);
        assert_eq!(store.metadata("search_counts_pending").unwrap(), None);
    }
}
