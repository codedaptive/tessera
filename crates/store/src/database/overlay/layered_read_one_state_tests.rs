//! `LayeredStore::read_one_state`: a quiet stack answers its read with two states, the overlay's then the base's; a commit to either layer, or a re-pin, during the read sends it round again.

mod integration {
    use crate::database::test_store::{file, writer};
    use crate::{IndexCompletion, LayerId, LayerState, LayeredStore, StateRead, Store, StoreBatch};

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

    #[test]
    fn zit_layered_read_one_state_reads_again_after_a_commit() {
        for case in ["overlay commit", "base commit", "write 0", "pin commit"] {
            let (dir, base) = writer("layered-read-one-state-commit");
            let base_writer = Store::open_writer(base.path()).unwrap();
            let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
            if case == "pin commit" {
                let files = [file("a.ts", "ha")];
                base_writer.write_batch(&StoreBatch { files: &files, ..Default::default() }).unwrap();
            }
            let mut reads = 0;
            let answer = layer.read_one_state(|stack| {
                reads += 1;
                let first = stack.write_count().is_ok();
                if reads == 1 {
                    match case {
                        "overlay commit" => { stack.overlay.write_batch(&StoreBatch::default())?; }
                        "base commit" => { base_writer.write_batch(&StoreBatch::default())?; }
                        "pin commit" => stack.pin_base(base_writer.content_revision()?)?,
                        _ => {}
                    }
                }
                Ok((first, stack.write_count().is_ok()))
            }).unwrap();
            let StateRead::Read { value, states } = answer else {
                panic!("{case}: expected a settled read");
            };
            assert_eq!(reads, if case == "write 0" { 1 } else { 2 }, "{case}: reads");
            assert_eq!(value, (true, true), "{case}: both reads succeeded");
            if case == "write 0" {
                assert_eq!(states[0].writes, 0, "{case}: overlay");
                assert_eq!(states[1].writes, 0, "{case}: base");
            }
        }
    }
}
