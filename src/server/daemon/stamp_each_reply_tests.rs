use super::stamp_each_reply::StampEachReply;
use crate::server::maintenance::{LastCall, MaintenanceClock};
use std::io::Write;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

#[test]
fn writes_pass_through_without_touching_and_each_flush_touches() {
    let last = Arc::new(LastCall::new(1));
    let now = Arc::new(AtomicU64::new(10));
    let clock: MaintenanceClock = {
        let now = now.clone();
        Arc::new(move || now.load(Ordering::SeqCst))
    };
    let mut bytes = Vec::new();
    {
        let mut writer = StampEachReply::new(&mut bytes, last.clone(), clock);
        writer.write_all(b"first\n").unwrap();
        assert_eq!(last.at(), 1);
        writer.flush().unwrap();
        assert_eq!(last.at(), 10);
        now.store(20, Ordering::SeqCst);
        writer.write_all(b"second\n").unwrap();
        assert_eq!(last.at(), 10);
        writer.flush().unwrap();
        assert_eq!(last.at(), 20);
    }
    assert_eq!(bytes, b"first\nsecond\n");
}
