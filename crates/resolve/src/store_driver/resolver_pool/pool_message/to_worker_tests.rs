use super::ToWorker;
use ::shared::{EdgeKind, UnresolvedReference};
use std::sync::mpsc;

fn reference(name: &str) -> UnresolvedReference {
    UnresolvedReference {
        from_node_id: "caller".into(), reference_name: name.into(),
        reference_kind: EdgeKind::Calls.into(), line: 7, column: 3,
        file_path: Some("a.rs".into()), language: None, candidates: None, row_id: Some(42),
    }
}

mod integration {
    use super::*;

    #[test]
    fn zit_a_chunk_and_a_forget_cross_a_thread_intact_and_in_order() {
        let (send, inbox) = mpsc::channel();
        std::thread::scope(|scope| {
            scope
                .spawn(move || {
                    send.send(ToWorker::ForgetSupertypes(vec!["Child".into()])).unwrap();
                    send.send(ToWorker::Chunk { batch: 3, index: 6, refs: vec![reference("alpha")] }).unwrap();
                })
                .join()
                .unwrap();
        });
        assert!(matches!(inbox.recv(), Ok(ToWorker::ForgetSupertypes(ids)) if ids == ["Child"]));
        assert!(matches!(inbox.recv(), Ok(ToWorker::Chunk { batch: 3, index: 6, refs }) if refs == [reference("alpha")]));
        assert!(inbox.recv().is_err());
    }
}
