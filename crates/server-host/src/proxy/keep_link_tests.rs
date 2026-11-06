use super::test_out::{fallback, SharedOut};
use super::{keep_link, DaemonRetry, ProxyLink};
use std::net::Shutdown;
use std::os::unix::net::UnixStream;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const MS: Duration = Duration::from_millis(1);

#[test]
fn without_retries_it_tries_once_and_a_closed_proxy_is_not_tried() {
    let link = ProxyLink::new(fallback(), Box::new(SharedOut::default()));
    let tries = Arc::new(AtomicUsize::new(0));
    let counted = tries.clone();
    let connect = move || {
        counted.fetch_add(1, Ordering::SeqCst);
        None
    };
    let no_sleep = |_: Duration| panic!("waited without retries");
    keep_link(&link, &connect, None, &no_sleep);
    assert_eq!(tries.load(Ordering::SeqCst), 1);
    link.close();
    keep_link(&link, &connect, None, &no_sleep);
    assert_eq!(tries.load(Ordering::SeqCst), 1);
}

/// Runs `keep_link` with `retry` over `answers` (None: no server; Some(n): a server whose connection lasts
/// n ms), and returns the waits it asked for; the proxy closes once every answer was given.
fn waits(retry: DaemonRetry, answers: Vec<Option<u64>>) -> Vec<Duration> {
    let link = ProxyLink::new(fallback(), Box::new(SharedOut::default()));
    let left = Mutex::new(answers.into_iter().rev().collect::<Vec<_>>());
    let closing = link.clone();
    let connect = move || -> Option<UnixStream> {
        let mut left = left.lock().unwrap();
        let answer = left.pop()?;
        if left.is_empty() {
            closing.close();
        }
        let lasts = answer?;
        let (ours, theirs) = UnixStream::pair().unwrap();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(lasts));
            theirs.shutdown(Shutdown::Both).unwrap();
        });
        Some(ours)
    };
    let asked = Mutex::new(Vec::new());
    keep_link(&link, &connect, Some(retry), &|wait| {
        asked.lock().unwrap().push(wait)
    });
    asked.into_inner().unwrap()
}

#[test]
fn the_wait_doubles_up_to_the_longest() {
    let retry = DaemonRetry {
        base: MS * 2,
        max: MS * 10,
    };
    let got = waits(retry, vec![None, None, None, None, None]);
    assert_eq!(got, vec![MS * 2, MS * 4, MS * 8, MS * 10]);
}

#[test]
fn a_link_that_stayed_up_as_long_as_the_longest_wait_starts_over() {
    let retry = DaemonRetry {
        base: MS,
        max: MS * 4,
    };
    // Two misses (1, 2), a server that stays 30 ms (past the 4 ms cap: back to 1), then a miss.
    let got = waits(retry, vec![None, None, Some(30), None]);
    assert_eq!(got, vec![MS, MS * 2, MS]);
}
