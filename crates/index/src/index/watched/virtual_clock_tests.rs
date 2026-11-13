use std::time::Duration;

use super::{PoolClock, VirtualClock};

#[test]
fn starts_at_zero_and_moves_only_by_each_skip() {
    let clock = VirtualClock::new();
    assert_eq!(clock.now(), Duration::ZERO);
    assert!(clock.skip(Duration::from_millis(50)));
    assert!(clock.skip(Duration::from_millis(100)));
    assert_eq!(clock.now(), Duration::from_millis(150));
}
