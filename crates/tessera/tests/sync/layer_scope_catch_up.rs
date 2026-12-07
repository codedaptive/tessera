//! Catch-up of an overlay whose folder's scope changed without a watcher.

use std::path::PathBuf;

use ::index::overlay::catch_up_overlay;
use ::index::{index_repo, IndexOptions, NoSearchSink};
use ::repo_state::GitVcs;
use ::store::Store;

use crate::support::{git, temp_tree, write, TempTree};

fn options(vcs: &GitVcs) -> IndexOptions<'_> {
    IndexOptions { indexed_at: Some(1_000), threads: 1, files_per_batch: 1, resolve: false, git: Some(vcs), ..IndexOptions::default() }
}

struct Fixture {
    tree: TempTree,
    folder: PathBuf,
    base: Store,
}

impl Fixture {
    fn new(name: &str, vcs: &GitVcs) -> Self {
        let tree = temp_tree(name);
        let root = tree.root.join("base");
        write(&root, "keep.rs", "pub fn keep() {}\n");
        write(&root, "out.rs", "pub fn out() {}\n");
        git(&root, &["init", "-q"]);
        git(&root, &["add", "."]);
        git(&root, &["commit", "-q", "-m", "base"]);
        let base = Store::open_writer(&tree.root.join("base.db")).unwrap();
        assert!(index_repo(&root, &base, &options(vcs), &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
        let folder = tree.root.join("folder");
        git(&tree.root, &["clone", "-q", root.to_str().unwrap(), folder.to_str().unwrap()]);
        write(&folder, ".git/info/exclude", "new.rs\n");
        write(&folder, "new.rs", "pub fn new_file() {}\n");
        Self { tree, folder, base }
    }

    fn catch_up(&self, vcs: &GitVcs) -> (Store, Option<::index::SyncResult>) {
        catch_up_overlay(&self.tree.root.join("layer.db"), Box::new(Store::open_reader(self.base.path()).unwrap()),
            vcs, &self.folder, false, &options(vcs), &mut |_| {}, None).unwrap()
    }
}

fn files(store: &Store) -> Vec<(String, String, ::shared::Language, u64, u32)> {
    let mut rows: Vec<_> = store.all_files().unwrap().into_iter().map(|f| (f.path, f.content_hash, f.language, f.size, f.node_count)).collect();
    rows.sort_by(|a, b| a.0.cmp(&b.0));
    rows
}

#[test]
fn zit_scope_layer_edit_rebuilds_the_merged_view() {
    let vcs = GitVcs::default();
    let f = Fixture::new("layer-scope-edit", &vcs);
    let (layer, result) = f.catch_up(&vcs);
    assert!(result.unwrap().success);
    assert!(layer.file_by_path("out.rs").unwrap().is_some());
    assert!(layer.file_by_path("new.rs").unwrap().is_none());
    drop(layer);
    write(&f.folder, ".git/info/exclude", "out.rs\n");
    let (layer, result) = f.catch_up(&vcs);
    assert!(result.is_some_and(|r| r.success), "scope edit must rebuild the current layer");
    assert!(layer.file_by_path("out.rs").unwrap().is_none());
    assert!(layer.file_by_path("new.rs").unwrap().is_some());
    let cold = Store::open_writer(&f.tree.root.join("cold.db")).unwrap();
    assert!(index_repo(&f.folder, &cold, &options(&vcs), &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
    assert_eq!(files(&layer), files(&cold));
}

#[test]
fn zit_scope_layer_empty_digest_rebuilds_once() {
    let vcs = GitVcs::default();
    let f = Fixture::new("layer-scope-empty", &vcs);
    let (layer, result) = f.catch_up(&vcs);
    assert!(result.unwrap().success);
    layer.set_metadata("layer_scope_digest", "", 1_000).unwrap();
    drop(layer);
    let (layer, result) = f.catch_up(&vcs);
    assert!(result.is_some_and(|r| r.success), "empty digest must rebuild the current layer");
    assert!(!layer.metadata("layer_scope_digest").unwrap().unwrap_or_default().is_empty());
    drop(layer);
    let (_, result) = f.catch_up(&vcs);
    assert!(result.is_none(), "the recorded digest must make the layer current");
}
