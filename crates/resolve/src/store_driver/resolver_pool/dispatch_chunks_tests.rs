use super::dispatch_chunks::dispatch_chunks;
use super::pool_batch::PoolBatch;
use super::pool_message::ToWorker;
use super::pool_test_support::reference;
use ::shared::UnresolvedReference;
use std::collections::VecDeque;
use std::sync::mpsc::{self, Receiver, Sender};

/// Begun batch `id` of `count` one-reference chunks named `<prefix><i>`, none sent yet.
fn batch(id: u64, prefix: &str, count: usize) -> PoolBatch {
    let chunks: Vec<_> = (0..count).map(|i| vec![reference(&format!("{prefix}{i}"))]).collect();
    PoolBatch { id, waiting: chunks.into_iter().enumerate(), outs: Vec::new(), left: count, ticks: Vec::new() }
}

fn inboxes(count: usize) -> (Vec<Sender<ToWorker>>, Vec<Receiver<ToWorker>>) {
    (0..count).map(|_| mpsc::channel()).unzip()
}

/// The chunks `inbox` holds, as (batch, index, refs), in the order they were sent.
fn received(inbox: &Receiver<ToWorker>) -> Vec<(u64, usize, Vec<UnresolvedReference>)> {
    inbox.try_iter().map(|message| match message {
        ToWorker::Chunk { batch, index, refs } => (batch, index, refs),
        ToWorker::ForgetSupertypes(_) => panic!("only chunks are dispatched"),
    }).collect()
}

fn waiting(batch: PoolBatch) -> Vec<(usize, Vec<UnresolvedReference>)> {
    batch.waiting.collect()
}

#[test]
fn zut_chunks_go_to_the_least_busy_worker_until_every_worker_holds_two() {
    let (senders, receivers) = inboxes(2);
    let mut in_flight = vec![0, 0];
    let mut open = VecDeque::from([batch(4, "r", 5)]);
    assert_eq!(dispatch_chunks(&senders, &mut in_flight, &mut open), Ok(()));
    assert_eq!(received(&receivers[0]), [(4, 0, vec![reference("r0")]), (4, 2, vec![reference("r2")])]);
    assert_eq!(received(&receivers[1]), [(4, 1, vec![reference("r1")]), (4, 3, vec![reference("r3")])]);
    assert_eq!(in_flight, [2, 2]);
    assert_eq!(waiting(open.pop_front().unwrap()), [(4, vec![reference("r4")])]);
}

#[test]
fn zut_the_earlier_batchs_waiting_chunks_go_before_the_later_batchs() {
    let (senders, receivers) = inboxes(2);
    let mut in_flight = vec![0, 0];
    let mut open = VecDeque::from([batch(0, "a", 3), batch(1, "b", 3)]);
    assert_eq!(dispatch_chunks(&senders, &mut in_flight, &mut open), Ok(()));
    assert_eq!(received(&receivers[0]), [(0, 0, vec![reference("a0")]), (0, 2, vec![reference("a2")])]);
    assert_eq!(received(&receivers[1]), [(0, 1, vec![reference("a1")]), (1, 0, vec![reference("b0")])]);
    assert_eq!(in_flight, [2, 2]);
    in_flight[1] -= 1;
    assert_eq!(dispatch_chunks(&senders, &mut in_flight, &mut open), Ok(()));
    assert_eq!(received(&receivers[1]), [(1, 1, vec![reference("b1")])]);
    assert!(open.pop_front().unwrap().waiting.next().is_none());
    assert_eq!(waiting(open.pop_front().unwrap()), [(2, vec![reference("b2")])]);
}

#[test]
fn zut_an_empty_batch_sends_nothing() {
    let (senders, receivers) = inboxes(2);
    let mut in_flight = vec![0, 0];
    let mut open = VecDeque::from([batch(0, "r", 0)]);
    assert_eq!(dispatch_chunks(&senders, &mut in_flight, &mut open), Ok(()));
    assert!(receivers.iter().all(|inbox| received(inbox).is_empty()));
    assert_eq!(in_flight, [0, 0]);
}

#[test]
fn zut_a_closed_inbox_is_an_error_naming_its_worker_and_counts_nothing() {
    let (senders, mut receivers) = inboxes(2);
    drop(receivers.remove(1));
    let mut in_flight = vec![1, 0];
    let mut open = VecDeque::from([batch(0, "r", 3)]);
    assert_eq!(dispatch_chunks(&senders, &mut in_flight, &mut open), Err("worker 1 stopped taking chunks".to_string()));
    assert_eq!(in_flight, [1, 0]);
    assert!(received(&receivers[0]).is_empty());
}
