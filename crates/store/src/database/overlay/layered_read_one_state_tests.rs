//! `LayeredStore::read_one_state`: a quiet stack answers its read with two states, the overlay's then the base's.

mod integration {
    use crate::database::test_store::writer;
    use crate::{IndexCompletion, LayerId, LayerState, LayeredStore, StateRead, StoreBatch};

    #[test]
    fn zit_layered_read_one_state() {
        let (dir, base) = writer("layered-read-one-state");
        base.finish_index_job(
            &StoreBatch::default(),
            &[("indexed_at_commit", "abc123")],
            1,
        )
        .unwrap();
        let base_path = base.path().to_path_buf();
        let overlay_path = dir.join("overlay.db");
        let layer = LayeredStore::create(&overlay_path, Box::new(base)).unwrap();
        layer.overlay.set_metadata("write_count", "4", 1).unwrap();
        let mut reads = 0;
        let answer = layer.read_one_state(|stack| {
            reads += 1;
            stack.write_count()
        });
        let expected = StateRead::Read {
            value: 4,
            states: vec![
                LayerState {
                    layer: LayerId::new(&overlay_path),
                    recorded_revision: None,
                    writes: 4,
                    completion: IndexCompletion::Complete,
                },
                LayerState {
                    layer: LayerId::new(&base_path),
                    recorded_revision: Some("abc123".into()),
                    writes: 1,
                    completion: IndexCompletion::Complete,
                },
            ],
        };
        assert_eq!(answer.unwrap(), expected);
        assert_eq!(reads, 1);
    }
}
