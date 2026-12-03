//! A seeded worktree catches up an uncommitted edit by folding only its dirty path.

use ::builder::seed::seed_from_sibling;
use ::index::overlay::sync_base;
use ::index::{index_repo, IndexOptions, NoSearchSink, INDEXED_AT_COMMIT_KEY};
use ::repo_state::GitVcs;
use ::store::{location::database_path, Store};

use crate::support::{git, snapshot, temp_tree, write};

fn options(vcs: &GitVcs) -> IndexOptions<'_> {
    IndexOptions { indexed_at: Some(1_000), threads: 1, files_per_batch: 1, resolve: false, git: Some(vcs), ..IndexOptions::default() }
}

#[test]
fn zit_seed_catch_up_folds_the_uncommitted_edit() {
    let tree = temp_tree("seed-catch-up-fold");
    let source = tree.root.join("source");
    let target = tree.root.join("target");
    for (path, body) in [
        ("edit.rs", "pub fn edit() {}\n"),
        ("one.rs", "pub fn one() {}\n"),
        ("two.rs", "pub fn two() {}\n"),
        ("three.rs", "pub fn three() {}\n"),
    ] {
        write(&source, path, body);
    }
    git(&source, &["init", "-q"]);
    write(&source, ".git/info/exclude", ".codegraph/\n");
    git(&source, &["add", "."]);
    git(&source, &["commit", "-q", "-m", "fixture"]);
    let head = git(&source, &["rev-parse", "HEAD"]);
    let vcs = GitVcs::default();
    let source_store = Store::open_writer(&database_path(&source)).unwrap();
    assert!(index_repo(&source, &source_store, &options(&vcs), &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
    source_store.close().unwrap();

    git(&source, &["worktree", "add", "-q", "--detach", target.to_str().unwrap(), "HEAD"]);
    seed_from_sibling(&target, &source, None).unwrap();
    write(&target, "edit.rs", "pub fn edited() {}\n");

    let store = Store::open_writer(&database_path(&target)).unwrap();
    let result = sync_base(&target, &store, &mut None, &vcs, &options(&vcs), &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    assert_eq!(result.modified, ["edit.rs"]);
    assert!(result.added.is_empty());
    assert!(result.removed.is_empty());
    assert_eq!(result.files_checked, 1, "files_checked={}, re-extracted={}", result.files_checked, result.extraction.files_discovered);
    assert_eq!(result.extraction.files_discovered, 1);
    assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap(), Some(head));

    let cold = Store::open_writer(&tree.root.join("cold.db")).unwrap();
    assert!(index_repo(&target, &cold, &options(&vcs), &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
    assert_eq!(files(&store), files(&cold));
    assert_eq!(answers(&store), answers(&cold));
}

/// Each file record without `modified_at`: the seed copies the sibling's rows, and a fold does not read the files it
/// leaves, so their stored times stay the sibling checkout's.
fn files(store: &Store) -> Vec<(String, String, ::shared::Language, u64, u32)> {
    let mut rows: Vec<_> = store.all_files().unwrap().into_iter().map(|f| (f.path, f.content_hash, f.language, f.size, f.node_count)).collect();
    rows.sort_by(|a, b| a.0.cmp(&b.0));
    rows
}

/// The snapshot's nodes, edges, references and pending count (`crate::support::snapshot`): its file record rows left
/// out (`files` compares them).
fn answers(store: &Store) -> Vec<String> {
    let records: std::collections::HashSet<String> = store.all_files().unwrap().iter().map(|f| format!("{f:?}")).collect();
    snapshot(store).into_iter().filter(|row| !records.contains(row)).collect()
}
