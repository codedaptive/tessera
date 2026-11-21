use super::chunk_runner::ChunkRunner;
use super::pool_message::{FromWorker, ToWorker};
use super::pool_worker::serve;
use super::ChunkOut;
use std::cell::RefCell;
use std::sync::mpsc;
use ::shared::{EdgeKind, UnresolvedReference};

fn reference(name: &str) -> UnresolvedReference {
    UnresolvedReference {
        from_node_id: "caller".into(), reference_name: name.into(),
        reference_kind: EdgeKind::Calls.into(), line: 1, column: 1,
        file_path: None, language: None, candidates: None, row_id: None,
    }
}

#[derive(Default)]
struct Runner { events: RefCell<Vec<String>>, fail: bool }
impl ChunkRunner for Runner {
    fn run(&self, refs: &[UnresolvedReference], tick: &mut dyn FnMut(usize)) -> Result<ChunkOut, String> {
        self.events.borrow_mut().push(format!("run:{}", refs[0].reference_name));
        tick(1);
        tick(2);
        if self.fail { Err("runner broke".into()) } else { Ok(ChunkOut::default()) }
    }
    fn forget_supertypes(&self, ids: &[String]) {
        self.events.borrow_mut().push(format!("forget:{}", ids.join(",")));
    }
}

#[test]
fn zut_serve_reports_ticks_then_done_and_respects_forget_order() {
    let runner = Runner::default();
    let (send, inbox) = mpsc::channel();
    let (outbox, receive) = mpsc::channel();
    send.send(ToWorker::ForgetSupertypes(vec!["base".into()])).unwrap();
    send.send(ToWorker::Chunk { batch: 5, index: 7, refs: vec![reference("call")] }).unwrap();
    drop(send);
    serve(3, &runner, inbox, &outbox);
    assert!(matches!(receive.recv().unwrap(), FromWorker::Tick { worker: 3, batch: 5, resolved: 1 }));
    assert!(matches!(receive.recv().unwrap(), FromWorker::Tick { worker: 3, batch: 5, resolved: 2 }));
    assert!(matches!(receive.recv().unwrap(), FromWorker::Done { worker: 3, batch: 5, index: 7, out } if out == ChunkOut::default()));
    assert!(receive.try_recv().is_err());
    assert_eq!(*runner.events.borrow(), ["forget:base", "run:call"]);
}

#[test]
fn zut_serve_reports_the_runner_error_with_worker_and_chunk() {
    let runner = Runner { fail: true, ..Runner::default() };
    let (send, inbox) = mpsc::channel();
    let (outbox, receive) = mpsc::channel();
    send.send(ToWorker::Chunk { batch: 8, index: 9, refs: vec![reference("bad")] }).unwrap();
    drop(send);
    serve(2, &runner, inbox, &outbox);
    assert!(matches!(receive.recv().unwrap(), FromWorker::Tick { worker: 2, batch: 8, resolved: 1 }));
    assert!(matches!(receive.recv().unwrap(), FromWorker::Tick { worker: 2, batch: 8, resolved: 2 }));
    assert!(matches!(receive.recv().unwrap(), FromWorker::Failed { worker: 2, batch: 8, index: 9, reason } if reason == "runner broke"));
}
