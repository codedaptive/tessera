//! `CODEGRAPH_BUILDER_COLD_BUILD_DELAY_MS` end to end (Orc #8388): a real builder process, started by `BuilderClient`
//! with the knob in its environment, reads it in its cold-build job. Set to an hour, the job parks holding
//! `rebuild.pid` (mode `cold-build`, the builder's pid) with no database yet, as the fork's cold-build.ts:107-117
//! (4fdda779) orders it; the client's stop then ends the wait, the build runs to its end and the builder exits.

use std::time::Duration;

use ::builder::EnsureOutcome;
use ::host_lock::writer::{read_writer_lock, REBUILD_LOCK_FILE};
use ::store::location::database_path;

use crate::builder_process_support::{builder_log, client_options, job_ended_ok, wait_until};
use crate::support::{temp_tree, write};
use crate::test_client::TestClient;

/// An hour: only the stop can end a wait this long inside the test's bounds.
const HOUR_MS: &str = "3600000";

#[test]
fn rit_the_knob_parks_a_cold_build_holding_rebuild_pid_until_the_stop_ends_the_wait() {
    let tree = temp_tree("builder-cold-build-delay");
    let (repo, state) = (tree.root.join("repo"), tree.root.join("state"));
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    let root = repo.to_string_lossy().into_owned();
    let mut options = client_options(&state, Duration::from_secs(20));
    options.envs.push(("CODEGRAPH_BUILDER_COLD_BUILD_DELAY_MS".into(), HOUR_MS.into()));
    let guard = TestClient::start(options);
    let client = guard.client.as_ref().unwrap();

    assert_eq!(client.ensure(&root, None), EnsureOutcome::Building { root: root.clone() });
    let pid = client.pid().expect("the builder runs");
    let parked = || {
        read_writer_lock(&repo, REBUILD_LOCK_FILE).is_some_and(|lock| lock.pid == pid && lock.mode == "cold-build")
    };
    assert!(wait_until(parked), "the builder never took rebuild.pid: {:?}", builder_log(&state));
    // Parked inside the delay: rebuild.pid is the builder's, the database is not made and the job has not ended.
    assert!(!database_path(&repo).exists(), "the database is built only after the wait");
    assert!(!job_ended_ok(&state, "cold-build", &root), "{:?}", builder_log(&state));
    assert_eq!(client.ensure(&root, None), EnsureOutcome::Building { root: root.clone() });

    client.stop();
    assert_eq!(client.pid(), None, "the stop ended an hour-long wait and the builder exited");
    assert!(job_ended_ok(&state, "cold-build", &root), "the build ran to its end: {:?}", builder_log(&state));
    assert!(database_path(&repo).is_file());
    assert_eq!(read_writer_lock(&repo, REBUILD_LOCK_FILE), None, "rebuild.pid released");
}
