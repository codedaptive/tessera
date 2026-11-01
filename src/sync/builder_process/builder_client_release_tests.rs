use std::time::{Duration, Instant};

use super::build_ask::BuildAsk;
use super::builder_client_test_support::{script, ANSWERING};
use super::BuilderClient;

#[test]
fn a_released_root_is_forgotten_and_the_builder_told() {
    let (options, _) = script(ANSWERING);
    let client = BuilderClient::start(options);
    client.ensure("/x/r", None);
    assert!(client.freshness("/x/r").is_some());
    client.release("/x/r");
    let state = client.shared.lock();
    assert!(state.held.is_empty() && state.fresh.is_empty());
    assert_eq!(state.next_id, 3, "the release went to the builder");
}

#[test]
fn a_builder_that_is_down_is_not_waited_for() {
    let (mut options, _) = script("");
    options.program = "/nonexistent/tessera".into();
    options.timings.up_wait = Duration::from_secs(60);
    let client = BuilderClient::start(options);
    {
        let mut state = client.shared.lock();
        state.held.insert("/x/r".into(), "/x/r".into());
        state.building.push(("/x/r".into(), BuildAsk { project_path: "/x/r".into(), anchor_root: None }));
    }
    let started = Instant::now();
    client.release("/x/r");
    assert!(started.elapsed() < Duration::from_secs(30));
    let state = client.shared.lock();
    assert!(state.held.is_empty() && state.building.is_empty());
}
