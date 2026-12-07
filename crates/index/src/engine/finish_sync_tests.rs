use std::time::Instant;

use super::engine_test_support::{empty_sync_result, hand_store};
use super::finish_sync::finish_sync;
use super::sync_run::SyncRun;
use crate::{
    GitIndexSnapshot, IndexOptions, INDEXED_AT_COMMIT_KEY, INDEXED_DIRTY_PATHS_KEY, INDEX_STATE_KEY, SCOPE_DIGEST_KEY,
};
use ::repo_state::git::fake_vcs::FakeVcs;
use ::repo_state::{Revision, Vcs};
use ::resolve_base::module_config::MODULE_CONFIG_METADATA_KEY;
use ::store::IndexCompletion::{self, Complete, Incomplete};

#[test]
fn finish_sync_finishes_a_marked_job_records_an_unmarked_one_in_one_write_and_a_step_as_advisory_metadata() {
    let git = FakeVcs {
        revision: Box::new(|_| Ok(Revision("head1".into()))),
        dirty_paths: Box::new(|_| Ok(vec![])),
        ..FakeVcs::default()
    };
    let vcs: &dyn Vcs = &git;
    let snapshot = GitIndexSnapshot { head: "head1".into(), stamp: "old".into(), dirty: Some(vec![]), clear: false };
    // (row, job_step, marked, git clear owed, success, full, git, resolve, metadata stored before,
    //  returned, completion, write count, index state, commit, dirty set written, module-config snapshot written,
    //  scope digest recorded)
    // Every row's options carry the scope digest "digest1": only a whole-tree sync that owns its job records it.
    // The seed store has finished one job (count 1); a marked or step row begins a job before the finish.
    #[rustfmt::skip]
    let rows: [(&str, bool, bool, bool, bool, bool, bool, bool, &[(&str, &str)], bool, IndexCompletion, u64, &str, Option<&str>, bool, bool, Option<&str>); 14] = [
        ("owned whole-tree sync: one finish with every pair, the scope digest included",
            false, true, false, true, true, true, true, &[], true, Complete, 2, "complete", Some("head1"), true, true, Some("digest1")),
        ("owned named sync: no index-state repair or digest, the stamp it started with kept",
            false, true, false, true, false, true, false, &[], true, Complete, 2, "indexing", None, true, false, None),
        ("owned sync with no pair: still finished",
            false, true, false, true, false, false, false, &[], true, Complete, 2, "indexing", None, false, false, None),
        ("owned unmarked named sync with git: one write of the dirty set and the snapshot, no finish",
            false, false, false, true, false, true, true, &[], true, Complete, 1, "indexing", None, true, true, None),
        ("owned unmarked whole-tree sync: one write of the index-state repair, the digest and the snapshot, no finish",
            false, false, false, true, true, false, true, &[], true, Complete, 1, "complete", None, false, true, Some("digest1")),
        ("owned unmarked whole-tree sync owing the clear: HEAD replaces the emptied commit",
            false, false, true, true, true, true, false, &[], true, Complete, 1, "complete", Some("head1"), true, false, Some("digest1")),
        ("owned unmarked named sync owing the clear: the commit left empty",
            false, false, true, true, false, true, false, &[], true, Complete, 1, "indexing", Some(""), true, false, None),
        ("owned unmarked sync whose pairs are all stored already: nothing written, revision kept",
            false, false, true, true, false, false, false, &[(INDEXED_AT_COMMIT_KEY, ""), (INDEXED_DIRTY_PATHS_KEY, "")],
            false, Complete, 1, "indexing", Some(""), true, false, None),
        ("owned unmarked sync with some pairs stored already: only the differing ones written",
            false, false, true, true, false, false, false, &[(INDEXED_AT_COMMIT_KEY, "")],
            true, Complete, 1, "indexing", Some(""), true, false, None),
        ("owned unmarked sync with no pair: nothing written",
            false, false, false, true, false, false, false, &[], false, Complete, 1, "indexing", None, false, false, None),
        ("a step of its caller's job: index-state repair and digest left to its caller, no finish",
            true, false, false, true, true, true, true, &[], false, Incomplete, 1, "indexing", Some("head1"), true, true, None),
        ("a sync that did not succeed: nothing",
            false, true, false, false, true, true, true, &[], false, Incomplete, 1, "indexing", None, false, false, None),
        ("an unmarked sync owing the clear that did not succeed: nothing",
            false, false, true, false, false, true, true, &[], false, Complete, 1, "indexing", None, false, false, None),
        ("a step that did not succeed: nothing",
            true, false, false, false, true, true, true, &[], false, Incomplete, 1, "indexing", None, false, false, None),
    ];
    for (i, row) in rows.into_iter().enumerate() {
        let (name, job_step, marked, owed, success, full, with_git, resolve, stored, moved, completion, count, state, commit, dirty, config, digest) =
            row;
        let (dir, store) = hand_store(&format!("finish-sync-{i}"), &[], &[]);
        store.set_metadata(INDEX_STATE_KEY, "indexing", 1).unwrap();
        for (key, value) in stored {
            store.set_metadata(key, value, 1).unwrap();
        }
        if marked || job_step {
            store.begin_index_job(1).unwrap();
        }
        let revision = store.revision().unwrap();
        let options = IndexOptions { job_step, resolve, scope_digest: Some("digest1".into()), ..IndexOptions::default() };
        let root = dir.join("project");
        let run = SyncRun { root: &root, store: &store, options: &options, indexed_at: 7, cancel: None, started: Instant::now() };
        let result = crate::SyncResult { success, ..empty_sync_result(0) };
        let git = with_git.then_some((vcs, &snapshot));
        assert_eq!(finish_sync(&run, full, git, &result, marked, owed).unwrap(), moved, "{name}");
        assert_eq!(store.revision().unwrap() != revision, moved, "{name}: only a write moves the revision");
        assert_eq!(store.completion().unwrap(), completion, "{name}");
        assert_eq!(store.write_count().unwrap(), count, "{name}");
        assert_eq!(store.metadata(INDEX_STATE_KEY).unwrap().as_deref(), Some(state), "{name}");
        assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap().as_deref(), commit, "{name}");
        assert_eq!(store.metadata(INDEXED_DIRTY_PATHS_KEY).unwrap().is_some(), dirty, "{name}");
        assert_eq!(store.metadata(MODULE_CONFIG_METADATA_KEY).unwrap().is_some(), config, "{name}");
        assert_eq!(store.metadata(SCOPE_DIGEST_KEY).unwrap().as_deref(), digest, "{name}");
    }
}
