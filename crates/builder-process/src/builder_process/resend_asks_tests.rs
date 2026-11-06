use std::time::Duration;

use super::build_ask::BuildAsk;
use super::client_state::ClientState;
use super::resend_asks::resend_asks;

fn ask(path: &str, anchor: Option<&str>) -> BuildAsk {
    BuildAsk { project_path: path.into(), anchor_root: anchor.map(str::to_string) }
}

#[test]
fn held_roots_then_builds_with_their_anchors_and_the_builds_are_forgotten() {
    let mut state = ClientState::new(Duration::from_millis(200));
    state.held.insert("/x/b".into(), "/x/b".into());
    state.held.insert("/x/a".into(), "/x/a".into());
    state.building.push(("/x/p".into(), ask("/x/p/src", Some("/x/p"))));
    state.building.push(("/x/w".into(), ask("/x/w", None)));
    let asks = resend_asks(&mut state);
    assert_eq!(asks, vec![ask("/x/a", None), ask("/x/b", None), ask("/x/p/src", Some("/x/p")), ask("/x/w", None)]);
    assert!(state.building.is_empty());
    assert_eq!(state.held.len(), 2, "held roots stay held");
}
