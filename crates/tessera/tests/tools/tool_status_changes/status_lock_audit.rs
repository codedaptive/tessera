//! Status calls share sync's measurement capacity, so tests serialize them with `status_calls()`.
//! This checks that a panic while holding the lock does not block the next caller: the mutex recovers from poisoning.

use super::status_calls::status_calls;

#[test]
fn the_status_lock_survives_a_test_that_panicked_holding_it() {
    let holder = std::thread::spawn(|| {
        let _status = status_calls();
        panic!("a status test failed while holding the status lock");
    });
    assert!(holder.join().is_err());
    drop(status_calls());
}
