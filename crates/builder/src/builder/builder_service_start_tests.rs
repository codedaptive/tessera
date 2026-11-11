use super::builder_test_support::recorded;
use super::builder_test_support::LONG;
use super::BuilderService;
use crate::BuilderQueueError;

mod integration {
    use super::*;

    #[test]
    fn one_service_at_a_time_uses_a_state_dir() {
        let recorded = recorded("service-start", LONG);
        let first = BuilderService::start(recorded.options.clone()).unwrap();
        let Err(error) = BuilderService::start(recorded.options.clone()) else {
            panic!("a second service on the same state dir starts")
        };
        assert!(matches!(error, BuilderQueueError::Busy { .. }), "{error:?}");
        drop(first);
        assert!(BuilderService::start(recorded.options.clone()).is_ok(), "the next one starts once the first is gone");
    }
}
