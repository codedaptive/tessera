use super::HousekeepingTimer;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

#[test]
fn zut_no_interval_starts_nothing() {
    let passes = Arc::new(AtomicUsize::new(0));
    let counted = passes.clone();
    let timer = HousekeepingTimer::start(None, Arc::new(move || {
        counted.fetch_add(1, Ordering::SeqCst);
    }));
    assert!(timer.is_none());
    assert_eq!(passes.load(Ordering::SeqCst), 0);
}
