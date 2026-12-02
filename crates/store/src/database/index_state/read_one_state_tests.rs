//! `Store::read_one_state`: a quiet store answers its read with its one state, on the writer and on a reader.

mod integration {
    use crate::database::test_store::{file, node, writer};
    use crate::{IndexCompletion, LayerId, LayerState, StateRead, Store, StoreBatch};

    #[test]
    fn zit_read_one_state() {
        let (_dir, store) = writer("read-one-state");
        let nodes = [node("a1", "alpha", "a.ts", 1)];
        let files = [file("a.ts", "ha")];
        let batch = StoreBatch {
            nodes: &nodes,
            files: &files,
            ..Default::default()
        };
        store
            .finish_index_job(&batch, &[("indexed_at_commit", "abc123")], 2)
            .unwrap();
        let expected = StateRead::Read {
            value: 1,
            states: vec![LayerState {
                layer: LayerId::new(store.path()),
                recorded_revision: Some("abc123".into()),
                writes: 1,
                completion: IndexCompletion::Complete,
            }],
        };
        let reader = Store::open_reader(store.path()).unwrap();
        for (case, opened) in [("writer", &store), ("reader", &reader)] {
            let mut reads = 0;
            let answer = opened.read_one_state(|s| {
                reads += 1;
                Ok(s.nodes_by_file("a.ts")?.len())
            });
            assert_eq!(answer.unwrap(), expected, "{case}");
            assert_eq!(reads, 1, "{case}: one read");
        }
    }
}
