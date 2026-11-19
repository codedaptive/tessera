use super::batch_in_flight::BatchInFlight;
use super::dispatch_chunks::dispatch_chunks;
use super::pool_message::ToWorker;
use super::pool_test_support::reference;
use ::shared::UnresolvedReference;
use std::sync::mpsc::{self, Receiver, Sender};

/// A batch of `count` one-reference chunks, none sent yet, over workers already holding `in_flight`.
fn batch(count: usize, in_flight: Vec<usize>) -> BatchInFlight {
    let chunks: Vec<_> = (0..count).map(|i| vec![reference(&format!("r{i}"))]).collect();
    BatchInFlight { waiting: chunks.into_iter().enumerate(), in_flight, outs: Vec::new(), left: count }
}

fn inboxes(count: usize) -> (Vec<Sender<ToWorker>>, Vec<Receiver<ToWorker>>) {
    (0..count).map(|_| mpsc::channel()).unzip()
}

/// The chunks `inbox` holds, in the order they were sent.
fn received(inbox: &Receiver<ToWorker>) -> Vec<(usize, Vec<UnresolvedReference>)> {
    inbox.try_iter().map(|message| match message {
        ToWorker::Chunk { index, refs } => (index, refs),
        ToWorker::ForgetSupertypes(_) => panic!("only chunks are dispatched"),
    }).collect()
}

#[test]
fn zut_chunks_go_to_the_least_busy_worker_until_every_worker_holds_two() {
    let (senders, receivers) = inboxes(2);
    let mut batch = batch(5, vec![0, 0]);
    assert_eq!(dispatch_chunks(&senders, &mut batch), Ok(()));
    assert_eq!(received(&receivers[0]), [(0, vec![reference("r0")]), (2, vec![reference("r2")])]);
    assert_eq!(received(&receivers[1]), [(1, vec![reference("r1")]), (3, vec![reference("r3")])]);
    assert_eq!(batch.in_flight, [2, 2]);
    assert_eq!(batch.waiting.collect::<Vec<_>>(), [(4, vec![reference("r4")])]);
}

#[test]
fn zut_an_empty_batch_sends_nothing() {
    let (senders, receivers) = inboxes(2);
    let mut batch = batch(0, vec![0, 0]);
    assert_eq!(dispatch_chunks(&senders, &mut batch), Ok(()));
    assert!(receivers.iter().all(|inbox| received(inbox).is_empty()));
    assert_eq!(batch.in_flight, [0, 0]);
}

#[test]
fn zut_a_closed_inbox_is_an_error_naming_its_worker_and_counts_nothing() {
    let (senders, mut receivers) = inboxes(2);
    drop(receivers.remove(1));
    let mut batch = batch(3, vec![1, 0]);
    assert_eq!(dispatch_chunks(&senders, &mut batch), Err("worker 1 stopped taking chunks".to_string()));
    assert_eq!(batch.in_flight, [1, 0]);
    assert!(received(&receivers[0]).is_empty());
}
