use crate::git::{default_vcs_under, Vcs};
use ccvcslib::{CallControl, Stop, VcsError};
use std::path::Path;
use std::time::Duration;

// A deadline already passed when each call starts: the bounded Vcs answers Stopped before any git runs, so no
// repository is needed and nothing is left locked.
#[test]
fn default_vcs_under_stops_at_a_passed_deadline() {
    let vcs = default_vcs_under(CallControl::default().deadline(Duration::ZERO));
    let dir = Path::new(".");
    let stopped = || Err(VcsError::Stopped { stop: Stop::DeadlinePassed, locks_left: vec![] });

    assert_eq!(vcs.working_copy_root(dir).map(|_| ()), stopped(), "working_copy_root");
    assert_eq!(vcs.shared_store(dir).map(|_| ()), stopped(), "shared_store");
    assert_eq!(vcs.own_repository(dir).map(|_| ()), stopped(), "own_repository");
}
