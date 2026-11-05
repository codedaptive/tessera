use super::stamp_each_line::StampEachLine;
use crate::server::maintenance::{LastCall, MaintenanceClock};
use std::io::{BufRead, Cursor, Read};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

#[test]
fn each_line_touches_the_clock_and_passes_bytes_unchanged() {
    let last = Arc::new(LastCall::new(1));
    let now = Arc::new(AtomicU64::new(10));
    let clock: MaintenanceClock = {
        let now = now.clone();
        Arc::new(move || now.load(Ordering::SeqCst))
    };
    let mut input = StampEachLine::new(Cursor::new(b"first\nsecond\n"), last.clone(), clock);
    let mut first = String::new();
    input.read_line(&mut first).unwrap();
    assert_eq!(first, "first\n");
    assert_eq!(last.at(), 10);
    now.store(20, Ordering::SeqCst);
    let mut second = String::new();
    input.read_line(&mut second).unwrap();
    assert_eq!(second, "second\n");
    assert_eq!(last.at(), 20);
}

#[test]
fn empty_input_does_not_touch_last_call() {
    let last = Arc::new(LastCall::new(1));
    let clock: MaintenanceClock = Arc::new(|| 10);
    let mut input = StampEachLine::new(Cursor::new(b""), last.clone(), clock);
    let mut bytes = Vec::new();
    input.read_to_end(&mut bytes).unwrap();
    assert!(bytes.is_empty());
    assert_eq!(last.at(), 1);
}
