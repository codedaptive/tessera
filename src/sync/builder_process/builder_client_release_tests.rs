use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

use super::apply_message::apply_message;

use super::build_ask::BuildAsk;
use super::builder_client_test_support::{script, ANSWERING};
use super::BuilderClient;

#[test]
fn a_released_root_is_forgotten_and_the_builder_told() {
    let (mut options, _) = script(ANSWERING);
    options.timings.stop_wait = Duration::from_secs(2);
    let client = BuilderClient::start(options);
    client.ensure("/x/r", None);
    assert!(client.freshness("/x/r").is_some());
    let started = Instant::now();
    client.release("/x/r");
    assert!(started.elapsed() < Duration::from_secs(1), "a reply does not wait out the release bound");
    let state = client.shared.lock();
    assert!(state.held.is_empty() && state.building.is_empty() && state.fresh.is_empty());
    assert!(state.pending.is_empty());
    assert_eq!(state.next_id, 3, "the release went to the builder");
    drop(state);
    client.stop();
}

#[test]
fn an_alive_builder_that_never_answers_release_is_bounded() {
    // The extra root's push records that release was read, even after release clears its own root's late push.
    let unanswered = ANSWERING.replace(
        "  case \"$line\" in",
        r#"  case "$line" in
    *'"op":"release"'*) printf '{"op":"freshness","state":{"root":"/x/r","watching":true,"degradedReason":null,"recovering":false,"pendingFiles":[]}}\n{"op":"freshness","state":{"root":"/release-read","watching":true,"degradedReason":null,"recovering":false,"pendingFiles":[]}}\n';;"#,
    );
    let (mut options, _) = script(&unanswered);
    // Short enough to distinguish the injected bound from the outer observation, without a real shutdown wait.
    options.timings.stop_wait = Duration::from_millis(50);
    let client = Arc::new(BuilderClient::start(options));
    client.ensure("/x/r", None);
    client.shared.lock().building.push(("/x/r".into(), BuildAsk { project_path: "/x/r".into(), anchor_root: None }));
    let (done, observed) = mpsc::channel();
    let releasing = client.clone();
    let worker = std::thread::spawn(move || {
        releasing.release("/x/r");
        let _ = done.send(());
    });
    let completed = observed.recv_timeout(Duration::from_secs(1)).is_ok();
    let (read, alive, forgotten, no_pending, late_reply_ignored) = {
        let mut state = client.shared.lock();
        let read = state.fresh.contains_key("/release-read");
        let forgotten = state.held.is_empty() && state.building.is_empty() && !state.fresh.contains_key("/x/r");
        let no_pending = state.pending.is_empty();
        apply_message(&mut state, serde_json::from_str(r#"{"id":2,"ok":true}"#).unwrap());
        (read, state.up, forgotten, no_pending, state.pending.is_empty())
    };
    // Stop and join before asserting: an unbounded release is woken even when the observation fails.
    client.stop();
    worker.join().unwrap();
    assert!(read && alive, "the builder read release and stayed alive without replying");
    assert!(completed, "release must return within the observation after its injected 50 ms bound");
    assert!(forgotten, "held, building and in-flight freshness pushes remain forgotten");
    assert!(no_pending, "a timed-out release must remove its pending RPC");
    assert!(late_reply_ignored, "a reply after the bound must not recreate a pending RPC");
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
    assert!(state.held.is_empty() && state.building.is_empty() && state.fresh.is_empty());
    assert!(state.pending.is_empty());
    assert_eq!(state.next_id, 1, "a down builder is sent no release RPC");
    drop(state);
    client.stop();
}
