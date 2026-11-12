use std::sync::mpsc;

use super::builder_test_support::{recorded, HANG, LONG};
use super::BuilderService;
use crate::BuilderQueueError;

mod integration {
    use super::*;

    #[test]
    fn one_service_at_a_time_uses_a_state_dir() {
        let recorded = recorded("service-start", LONG);
        let first = BuilderService::start(recorded.options.clone()).unwrap();
        let (released, on_release) = mpsc::channel::<()>();
        first.shared.lock().queue.released = Some(released);
        let Err(error) = BuilderService::start(recorded.options.clone()) else {
            panic!("a second service on the same state dir starts")
        };
        assert!(matches!(error, BuilderQueueError::Busy { .. }), "{error:?}");
        drop(first);
        // The sender drops after the lease, so disconnection means the lease was released.
        assert_eq!(
            on_release.recv_timeout(HANG),
            Err(mpsc::RecvTimeoutError::Disconnected),
            "hang guard: the first service's queue lease was not released within {HANG:?}"
        );
        assert!(BuilderService::start(recorded.options.clone()).is_ok(), "the next one starts once the first is gone");
    }
}
