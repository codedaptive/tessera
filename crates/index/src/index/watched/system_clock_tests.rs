use std::time::Duration;

use super::{PoolClock, SystemClock};

#[test]
fn never_skips_a_wait() {
    assert!(!SystemClock::new().skip(Duration::from_secs(3600)));
}
