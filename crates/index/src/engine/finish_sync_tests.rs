use std::time::Instant;

use super::engine_test_support::{empty_sync_result, hand_store};
use super::finish_sync::finish_sync;
use super::sync_run::SyncRun;
use crate::{GitIndexSnapshot, IndexOptions, INDEXED_AT_COMMIT_KEY, INDEXED_DIRTY_PATHS_KEY, INDEX_STATE_KEY};
use ::repo_state::git::fake_vcs::FakeVcs;
use ::repo_state::{Revision, Vcs};
use ::resolve_base::module_config::MODULE_CONFIG_METADATA_KEY;
use ::store::IndexCompletion::{self, Complete, Incomplete};

#[test]
fn finish_sync_finishes_a_successful_marked_job_in_one_write_and_a_step_or_an_unmarked_sync_with_advisory_metadata() {
    let git = FakeVcs {
        revision: Box::new(|_| Ok(Revision("head1".into()))),
        dirty_paths: Box::new(|_| Ok(vec![])),
        ..FakeVcs::default()
    };
    let vcs: &dyn Vcs = &git;
    let snapshot = GitIndexSnapshot { head: "head1".into(), stamp: "old".into(), dirty: Some(vec![]) };
    // (row, job_step, marked, success, full, git, resolve,
    //  returned, completion, write count, index state, commit, dirty set written, module-config snapshot written)
    // The seed store has finished one job (count 1); a marked or step row begins a job before the finish.
    #[rustfmt::skip]
    let rows: [(&str, bool, bool, bool, bool, bool, bool, bool, IndexCompletion, u64, &str, Option<&str>, bool, bool); 9] = [
        ("owned whole-tree sync: one finish with every pair",
            false, true, true, true, true, true, true, Complete, 2, "complete", Some("head1"), true, true),
        ("owned named sync: no index-state repair, the stamp it started with kept",
            false, true, true, false, true, false, true, Complete, 2, "indexing", None, true, false),
        ("owned sync with no pair: still finished",
            false, true, true, false, false, false, true, Complete, 2, "indexing", None, false, false),
        ("owned unmarked named sync with git: no finish, the dirty set and the snapshot as metadata",
            false, false, true, false, true, true, false, Complete, 1, "indexing", None, true, true),
        ("owned unmarked whole-tree sync: no finish, the index-state repair and the snapshot as metadata",
            false, false, true, true, false, true, false, Complete, 1, "complete", None, false, true),
        ("a step of its caller's job: the pairs as metadata, no finish",
            true, false, true, true, true, true, false, Incomplete, 1, "complete", Some("head1"), true, true),
        ("a sync that did not succeed: nothing",
            false, true, false, true, true, true, false, Incomplete, 1, "indexing", None, false, false),
        ("an unmarked sync that did not succeed: nothing",
            false, false, false, false, true, true, false, Complete, 1, "indexing", None, false, false),
        ("a step that did not succeed: nothing",
            true, false, false, true, true, true, false, Incomplete, 1, "indexing", None, false, false),
    ];
    for (i, row) in rows.into_iter().enumerate() {
        let (name, job_step, marked, success, full, with_git, resolve, moved, completion, count, state, commit, dirty, config) =
            row;
        let (dir, store) = hand_store(&format!("finish-sync-{i}"), &[], &[]);
        store.set_metadata(INDEX_STATE_KEY, "indexing", 1).unwrap();
        if marked || job_step {
            store.begin_index_job(1).unwrap();
        }
        let revision = store.revision().unwrap();
        let options = IndexOptions { job_step, resolve, ..IndexOptions::default() };
        let root = dir.join("project");
        let run = SyncRun { root: &root, store: &store, options: &options, indexed_at: 7, cancel: None, started: Instant::now() };
        let result = crate::SyncResult { success, ..empty_sync_result(0) };
        let git = with_git.then_some((vcs, &snapshot));
        assert_eq!(finish_sync(&run, full, git, &result, marked).unwrap(), moved, "{name}");
        assert_eq!(store.revision().unwrap() != revision, moved, "{name}: only a finish moves the revision");
        assert_eq!(store.completion().unwrap(), completion, "{name}");
        assert_eq!(store.write_count().unwrap(), count, "{name}");
        assert_eq!(store.metadata(INDEX_STATE_KEY).unwrap().as_deref(), Some(state), "{name}");
        assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap().as_deref(), commit, "{name}");
        assert_eq!(store.metadata(INDEXED_DIRTY_PATHS_KEY).unwrap().is_some(), dirty, "{name}");
        assert_eq!(store.metadata(MODULE_CONFIG_METADATA_KEY).unwrap().is_some(), config, "{name}");
    }
}
