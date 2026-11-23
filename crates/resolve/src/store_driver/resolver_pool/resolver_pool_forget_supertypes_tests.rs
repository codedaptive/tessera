mod integration {
    use super::super::pool_message::{FromWorker, ToWorker};
    use super::super::pool_test_support::{output, reference};
    use super::super::worker_inbox::WorkerInbox;
    use super::super::ResolverPool;
    use std::sync::mpsc;

    #[test]
    fn zit_forget_is_delivered_to_each_worker_before_its_next_chunk() {
        std::thread::scope(|scope| {
            let body = move |worker, inbox: WorkerInbox, out: mpsc::Sender<FromWorker>| {
                out.send(FromWorker::Ready { worker }).unwrap();
                let mut forgot = false;
                while let Ok(msg) = inbox.recv() {
                    match msg {
                        ToWorker::ForgetSupertypes(ids) => forgot = ids == ["type"],
                        ToWorker::Chunk { batch, index, refs } => {
                            if !forgot {
                                let _ = out.send(FromWorker::Failed {
                                    worker,
                                    batch,
                                    index,
                                    reason: "not forgotten".into(),
                                });
                                continue;
                            }
                            out.send(FromWorker::Tick {
                                worker,
                                batch,
                                resolved: refs.len(),
                            })
                            .unwrap();
                            out.send(FromWorker::Done {
                                batch,
                                index,
                                out: output(&refs),
                            })
                            .unwrap();
                        }
                    }
                }
            };
            let pool = ResolverPool::start_with(scope, 2, body).unwrap();
            pool.forget_supertypes(&["type".into()]);
            let out = pool
                .resolve_batch(
                    vec![vec![reference("a")], vec![reference("b")]],
                    &mut |_| {},
                )
                .unwrap();
            assert_eq!(
                out.unresolved
                    .iter()
                    .map(|r| r.reference_name.as_str())
                    .collect::<Vec<_>>(),
                ["a", "b"]
            );
        });
    }
}
