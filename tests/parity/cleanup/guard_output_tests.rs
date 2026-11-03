//! The natural-exit/group-observation hang guard matches the 20 s stop budget, not one production `ps` child's 2 s cap.
use std::time::Duration;

use super::natural_collection_allowance;

#[test]
fn natural_collection_allowance_is_the_twenty_second_stop_budget() {
    assert_eq!(natural_collection_allowance(), Duration::from_secs(20));
}
