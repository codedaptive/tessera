use super::{fresh_sync_failure::FreshSyncFailure, settle_fresh_sync::settle_fresh_sync};
use std::sync::atomic::AtomicBool;
use std::sync::mpsc;

#[test]
fn zut_sent_result_writes_nothing() {
    let (tx, rx) = mpsc::channel();
    tx.send(Err(FreshSyncFailure::Failed("boom".into()))).unwrap();
    let mut err = Vec::new();
    settle_fresh_sync(rx, 0, &AtomicBool::new(true), &mut err);
    assert_eq!(err, b"");
}

#[test]
fn zut_disconnected_sender_writes_nothing() {
    let (tx, rx) = mpsc::channel();
    drop(tx);
    let mut err = Vec::new();
    settle_fresh_sync(rx, 0, &AtomicBool::new(true), &mut err);
    assert_eq!(err, b"");
}

#[test]
fn zut_live_sender_at_zero_cap_writes_warning() {
    let (_tx, rx) = mpsc::channel();
    let mut err = Vec::new();
    settle_fresh_sync(rx, 0, &AtomicBool::new(true), &mut err);
    assert_eq!(String::from_utf8(err).unwrap(), "The sync started by --fresh is still running after CODEGRAPH_FRESH_SETTLE_TIMEOUT_MS (0 ms); exiting without closing the index, so the files it did not reach are left for the next sync.\n");
}

#[test]
fn zut_live_routed_sender_at_zero_cap_writes_builder_warning() {
    let (_tx, rx) = mpsc::channel();
    let mut err = Vec::new();
    settle_fresh_sync(rx, 0, &AtomicBool::new(false), &mut err);
    assert_eq!(String::from_utf8(err).unwrap(), "The sync started by --fresh is still running after CODEGRAPH_FRESH_SETTLE_TIMEOUT_MS (0 ms); exiting; the sync keeps running in the CodeGraph server's index builder.\n");
}
