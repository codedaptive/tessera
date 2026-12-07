//! The full reconcile's heal end to end: a small Python project cold-built into a store, one file's row wiped (its
//! nodes gone, its record left with no nodes, no errors and the content hash still matching disk), another file
//! edited, then a whole-tree sync. The synced store is compared row by row with a cold build of the final tree.

use std::path::Path;
use std::sync::atomic::AtomicBool;

use ::shared::{EdgeKind, FileRecord, Node, ReferenceKind, UnresolvedReference};
use ::store::{IndexCompletion, Store, StoreBatch};
use ::index::{index_repo, sync_repo, IndexOptions, NoSearchSink};

use crate::support::{temp_tree, write};

/// Two callers importing from one module. Nothing calls into `main.py`, so wiping it removes no other file's edge
/// that only re-extracting that other file would bring back.
fn project(root: &Path) {
    write(root, "util.py", "def helper():\n    return 1\n\n\ndef other():\n    return 2\n");
    write(root, "main.py", "from util import helper\n\n\ndef run():\n    return helper()\n");
    write(root, "extra.py", "from util import other\n\n\ndef go():\n    return other()\n");
}

fn options() -> IndexOptions<'static> {
    IndexOptions { indexed_at: Some(1_000), threads: 2, ..IndexOptions::default() }
}

fn build(root: &Path, db: &Path) -> Store {
    let store = Store::open_writer(db).unwrap();
    let result = index_repo(root, &store, &options(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    store
}

/// The wipe an interrupted extraction's write leaves: the file's rows deleted, its record written back with no
/// nodes and no errors, same content hash and stat.
fn wipe(store: &Store, path: &str) {
    let before = store.file_by_path(path).unwrap().unwrap();
    store.delete_file_rows(path).unwrap();
    let wiped = FileRecord { node_count: 0, errors: None, ..before };
    store.write_batch(&StoreBatch { files: &[wiped], ..StoreBatch::default() }).unwrap();
}

/// Every file record (its `modified_at` and `indexed_at` left out), node (its `updated_at` zeroed), edge and
/// reference (its database row id left out), as sorted lines, and the pending-reference count.
fn snapshot(store: &Store) -> Vec<String> {
    let kinds: Vec<ReferenceKind> =
        EdgeKind::ALL.iter().map(|kind| ReferenceKind::Edge(*kind)).chain([ReferenceKind::FunctionRef]).collect();
    let mut rows = Vec::new();
    for file in store.all_files().unwrap() {
        rows.push(format!(
            "file {} {} {:?} size {} nodes {} errors {:?} generated {:?}",
            file.path, file.content_hash, file.language, file.size, file.node_count, file.errors, file.generated
        ));
        let nodes = store.nodes_by_file(&file.path).unwrap();
        let ids: Vec<&str> = nodes.iter().map(|n| n.id.as_str()).collect();
        rows.extend(store.edges_out_of(&ids, &[]).unwrap().iter().map(|e| format!("edge {e:?}")));
        let references = store.references_from_nodes(&ids, &kinds).unwrap();
        rows.extend(references.into_iter().map(|r| format!("reference {:?}", UnresolvedReference { row_id: None, ..r })));
        rows.extend(nodes.into_iter().map(|n| format!("node {:?}", Node { updated_at: 0, ..n })));
    }
    rows.push(format!("pending references: {}", store.counts().unwrap().pending_references));
    rows.sort();
    rows
}

#[test]
fn zit_freshness_u1b_cancelled_whole_tree_heal_is_incomplete() {
    let tree = temp_tree("freshness-cancel-heal");
    let root = tree.root.join("repo");
    project(&root);
    let store = build(&root, &tree.root.join("index.db"));
    wipe(&store, "main.py");
    assert_eq!(store.completion().unwrap(), IndexCompletion::Complete);
    let cancel = AtomicBool::new(true);
    let result = sync_repo(&root, &store, &options(), &mut NoSearchSink, &mut |_| {}, Some(&cancel)).unwrap();
    assert!(result.cancelled, "{result:?}");
    assert!(store.file_by_path("main.py").unwrap().is_none());
    assert_eq!(store.completion().unwrap(), IndexCompletion::Incomplete);
}

#[test]
fn rit_a_wiped_row_and_an_edit_sync_to_what_a_cold_build_of_the_final_tree_stores() {
    let tree = temp_tree("sync-heal");
    let root = tree.root.join("repo");
    project(&root);
    let store = build(&root, &tree.root.join("index.db"));
    wipe(&store, "main.py");
    write(&root, "extra.py", "from util import other, helper\n\n\ndef go():\n    return other()\n\n\ndef again():\n    return helper()\n");
    let result = sync_repo(&root, &store, &options(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(result.success && result.warnings.is_empty(), "{result:?}");

    let cold = build(&root, &tree.root.join("cold.db"));
    assert_eq!(snapshot(&store), snapshot(&cold));
    assert_eq!(result.added, ["main.py"], "the healed row's file is new to the sync");
    assert_eq!(result.modified, ["extra.py"]);
    assert_eq!(result.unchanged, 1);
}
