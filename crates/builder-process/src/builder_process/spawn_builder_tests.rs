use std::sync::Arc;

use super::builder_client_test_support::{script, LIMIT};
use super::client_shared::ClientShared;
use super::spawn_builder::spawn_builder;
use super::when_up::when_up;

#[test]
fn a_stopping_client_starts_nothing() {
    let (options, _) = script("");
    let shared = Arc::new(ClientShared::new(options));
    let mut state = shared.lock();
    state.stopping = true;
    spawn_builder(&shared, &mut state);
    assert!(state.child.is_none() && state.restart_at.is_none());
}

mod integration {
    use super::*;

    #[test]
    fn the_child_gets_the_extra_variables_and_becomes_the_current_one() {
        let (mut options, _) = script(r#"printf '{"op":"ready","pid":1}\n'; printf '{"op":"released","root":"%s"}\n' "$EXTRA"; read -r line"#);
        options.envs.push(("EXTRA".into(), "/from/env".into()));
        let shared = Arc::new(ClientShared::new(options));
        shared.lock().held.insert("/from/env".into(), "/from/env".into());
        spawn_builder(&shared, &mut shared.lock());
        assert_eq!(shared.lock().generation, 1);
        let (mut state, up) = when_up(&shared, shared.lock(), LIMIT);
        assert!(up);
        while !state.held.is_empty() {
            state = shared.wait(state, LIMIT);
        }
        assert!(state.child.is_some(), "the `released` naming $EXTRA arrived from the current child");
        // Closing its stdin ends the script, which otherwise waits on `read` until the test binary exits.
        state.child.as_mut().unwrap().stdin = None;
    }

    #[test]
    fn a_program_that_cannot_run_schedules_the_next_try() {
        let (mut options, _) = script("");
        options.program = "/nonexistent/tessera".into();
        let shared = Arc::new(ClientShared::new(options));
        let mut state = shared.lock();
        spawn_builder(&shared, &mut state);
        assert!(state.child.is_none());
        assert!(state.restart_at.is_some());
        assert_eq!(state.generation, 0);
    }
}
