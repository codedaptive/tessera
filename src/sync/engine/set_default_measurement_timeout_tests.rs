// Never called here: setting it would change the default every other src unit test reads (one shared binary).
// tests/sync/changes_since_index.rs proves its effect.

use std::time::Duration;

use super::set_default_measurement_timeout::set_default_measurement_timeout;

#[test]
fn it_takes_a_duration_and_returns_nothing() {
    let _: fn(Duration) = set_default_measurement_timeout;
}
