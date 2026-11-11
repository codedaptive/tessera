use std::time::Duration;

use super::super::builder_test_support::service;
use super::super::BuilderService;

mod integration {
    use super::*;

    #[test]
    fn explicit_stop_is_still_available_through_the_guard() {
        let (mut guard, _recorded) = service("service-borrow-mut");
        let borrowed: &mut BuilderService = &mut guard;
        borrowed.stop(Duration::from_secs(60));
        assert!(borrowed.threads.lock().unwrap().is_empty());
        assert!(borrowed.shared.lock().runner_done);
    }
}
