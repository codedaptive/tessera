use std::time::Duration;

use super::build_ask::BuildAsk;
use super::client_state::ClientState;
use super::record_outcome::record_outcome;
use crate::sync::EnsureOutcome;

fn state() -> ClientState {
    ClientState::new(Duration::from_millis(200))
}

#[test]
fn ready_is_held_and_no_longer_building() {
    let mut state = state();
    record_outcome(&mut state, &EnsureOutcome::Building { root: "/x/r".into() }, "/x/r/src", None);
    record_outcome(&mut state, &EnsureOutcome::Ready { root: "/x/r".into() }, "/x/r", None);
    assert_eq!(state.held.get("/x/r"), Some(&"/x/r".to_string()));
    assert!(state.building.is_empty());
}

#[test]
fn building_keeps_the_calls_path_and_anchor_newest_last() {
    let mut state = state();
    record_outcome(&mut state, &EnsureOutcome::Building { root: "/x/a".into() }, "/x/a/sub", Some("/x/a"));
    record_outcome(&mut state, &EnsureOutcome::Building { root: "/x/b".into() }, "/x/b", None);
    record_outcome(&mut state, &EnsureOutcome::Building { root: "/x/a".into() }, "/x/a/other", Some("/x/a"));
    let keys: Vec<&str> = state.building.iter().map(|(k, _)| k.as_str()).collect();
    assert_eq!(keys, vec!["/x/b", "/x/a"]);
    assert_eq!(state.building[1].1, BuildAsk { project_path: "/x/a/other".into(), anchor_root: Some("/x/a".into()) });
}

#[test]
fn past_256_builds_the_oldest_is_dropped() {
    let mut state = state();
    for n in 0..257 {
        record_outcome(&mut state, &EnsureOutcome::Building { root: format!("/x/{n}") }, &format!("/x/{n}"), None);
    }
    assert_eq!(state.building.len(), 256);
    assert_eq!(state.building[0].0, "/x/1");
}

#[test]
fn none_and_a_stopping_client_record_nothing() {
    let mut state = state();
    record_outcome(&mut state, &EnsureOutcome::NoIndex {}, "/x/r", None);
    state.stopping = true;
    record_outcome(&mut state, &EnsureOutcome::Ready { root: "/x/r".into() }, "/x/r", None);
    assert!(state.held.is_empty() && state.building.is_empty());
}
