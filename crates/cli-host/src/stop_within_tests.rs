use super::stop_within::stop_within;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Arc};
use std::time::Duration;

// A generous timeout bounds waits for the test threads without testing their speed.
const HANG_GUARD: Duration = Duration::from_secs(10);

mod integration {
    use super::*;

    #[test]
    fn overrun_releases_a_blocked_stop_on_the_calling_thread() {
        let (done_tx, done_rx) = mpsc::channel();
        let (stop_returning_tx, stop_returning_rx) = mpsc::channel();
        let (watcher_release_tx, watcher_release_rx) = mpsc::channel();
        std::thread::spawn(move || {
            let caller = std::thread::current().id();
            let (release_tx, release_rx) = mpsc::channel();
            let calls = Arc::new(AtomicUsize::new(0));
            let overrun_calls = Arc::clone(&calls);
            stop_within(
                Duration::from_millis(50),
                || {
                    assert_eq!(std::thread::current().id(), caller);
                    release_rx.recv().unwrap();
                    stop_returning_tx.send(()).unwrap();
                },
                move || {
                    overrun_calls.fetch_add(1, Ordering::SeqCst);
                    release_tx.send(()).unwrap();
                    let _ = watcher_release_rx.recv();
                },
            );
            done_tx.send(calls.load(Ordering::SeqCst)).unwrap();
        });
        stop_returning_rx
            .recv_timeout(HANG_GUARD)
            .expect("overrun did not release stop");
        assert!(
            done_rx.recv_timeout(Duration::from_millis(100)).is_err(),
            "returned before the watcher ended"
        );
        watcher_release_tx.send(()).unwrap();
        assert_eq!(
            done_rx
                .recv_timeout(HANG_GUARD)
                .expect("stop_within hung"),
            1
        );
    }

    #[test]
    fn immediate_stop_cancels_the_long_watcher_without_calling_overrun() {
        let (done_tx, done_rx) = mpsc::channel();
        let calls = Arc::new(AtomicUsize::new(0));
        let overrun_calls = Arc::clone(&calls);
        std::thread::spawn(move || {
            stop_within(
                Duration::from_secs(60),
                || {},
                move || {
                    overrun_calls.fetch_add(1, Ordering::SeqCst);
                },
            );
            done_tx.send(()).unwrap();
        });
        done_rx
            .recv_timeout(HANG_GUARD)
            .expect("watcher did not end promptly");
        assert_eq!(calls.load(Ordering::SeqCst), 0);
    }
}
