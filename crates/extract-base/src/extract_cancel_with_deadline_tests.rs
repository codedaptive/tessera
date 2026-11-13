use crate::ExtractCancel;
use std::time::{Duration, Instant};

#[test]
fn past_deadline_is_already_set() {
    let deadline = Instant::now().checked_sub(Duration::from_secs(60)).unwrap();
    assert!(ExtractCancel::with_deadline(deadline).is_set());
}

#[test]
fn future_deadline_is_not_set_until_explicitly_cancelled() {
    let cancel = ExtractCancel::with_deadline(Instant::now() + Duration::from_secs(3600));
    assert!(!cancel.is_set());
    cancel.set();
    assert!(cancel.is_set());
}
