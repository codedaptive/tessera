use super::heal_segment_vocab_under_lock::heal_segment_vocab_under_lock;
use std::cell::RefCell;
use std::rc::Rc;

struct Guard(Rc<RefCell<Vec<&'static str>>>);
impl Drop for Guard {
    fn drop(&mut self) { self.0.borrow_mut().push("drop"); }
}

#[test]
fn zut_populated_vocab_skips_lock_and_heal() {
    assert!(heal_segment_vocab_under_lock(
        || Ok::<_, ()>(false),
        || -> std::io::Result<Option<Guard>> { panic!("lock called") },
        || -> Result<bool, ()> { panic!("heal called") },
    ));
}

#[test]
fn zut_failed_empty_read_skips_lock_and_heal() {
    assert!(heal_segment_vocab_under_lock(
        || Err::<bool, _>(()),
        || -> std::io::Result<Option<Guard>> { panic!("lock called") },
        || -> Result<bool, ()> { panic!("heal called") },
    ));
}

#[test]
fn zut_lock_error_returns_false_without_healing() {
    assert!(!heal_segment_vocab_under_lock(
        || Ok::<_, ()>(true),
        || -> std::io::Result<Option<Guard>> { Err(std::io::Error::other("lock failed")) },
        || -> Result<bool, ()> { panic!("heal called") },
    ));
}

#[test]
fn zut_busy_lock_returns_false_without_healing() {
    assert!(!heal_segment_vocab_under_lock(
        || Ok::<_, ()>(true),
        || Ok::<Option<Guard>, std::io::Error>(None),
        || -> Result<bool, ()> { panic!("heal called") },
    ));
}

#[test]
fn zut_heal_true_returns_true_and_drops_guard_after_heal() {
    let events = Rc::new(RefCell::new(Vec::new()));
    assert!(heal_segment_vocab_under_lock(
        || Ok::<_, ()>(true),
        || { events.borrow_mut().push("lock"); Ok(Some(Guard(events.clone()))) },
        || { events.borrow_mut().push("heal"); Ok(true) },
    ));
    assert_eq!(*events.borrow(), ["lock", "heal", "drop"]);
}

#[test]
fn zut_heal_false_returns_false_and_releases_guard() {
    let events = Rc::new(RefCell::new(Vec::new()));
    assert!(!heal_segment_vocab_under_lock(
        || Ok::<_, ()>(true),
        || { events.borrow_mut().push("lock"); Ok(Some(Guard(events.clone()))) },
        || { events.borrow_mut().push("heal"); Ok(false) },
    ));
    assert_eq!(*events.borrow(), ["lock", "heal", "drop"]);
}

#[test]
fn zut_heal_error_returns_false_and_releases_guard() {
    let events = Rc::new(RefCell::new(Vec::new()));
    assert!(!heal_segment_vocab_under_lock(
        || Ok::<_, ()>(true),
        || { events.borrow_mut().push("lock"); Ok(Some(Guard(events.clone()))) },
        || { events.borrow_mut().push("heal"); Err(()) },
    ));
    assert_eq!(*events.borrow(), ["lock", "heal", "drop"]);
}
