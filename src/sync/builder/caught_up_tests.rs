use super::builder_test_support::{indexed_repo, service};
use super::caught_up::caught_up;
use super::hold_result::HoldResult;
use super::hold_root::hold_root;

#[test]
fn a_root_not_held_answers_at_once() {
    let (service, recorded) = service("caught-up-unheld");
    caught_up(&service.shared, "/nowhere");
    assert!(recorded.jobs.all().is_empty());
}

#[test]
fn a_held_root_answers_once_its_catch_up_ran() {
    let (service, recorded) = service("caught-up");
    let root = indexed_repo("caught-up-repo");
    assert_eq!(hold_root(&service.shared, &root), HoldResult::Held);
    caught_up(&service.shared, &root.to_string_lossy());
    let key = root.to_string_lossy().into_owned();
    assert!(recorded.jobs.all().iter().any(|l| l.ends_with(&format!("job end catch-up {key} ok"))));
    assert!(service.shared.lock().holds[&key].caught_up);
}
