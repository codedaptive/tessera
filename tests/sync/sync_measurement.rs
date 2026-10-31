//! The one-file sync measurement on this repository's own `src/`: a copy of it cold-built into a store, one file
//! edited, then synced by its named path and, after a second edit, by a whole-tree reconcile, and after a third,
//! by its named path with an in-memory resolution context. It prints its numbers; it asserts only that each sync
//! found exactly the one change, that the store's counts match a cold build, and that resolution ran.
//!
//! Run once: `make zone-test-one DIR=tests/sync CARGO_TEST_ARGS="--release -- --ignored --nocapture sync_measurement"`.

use std::path::Path;
use std::time::Instant;

use tessera::resolve::context::MemoryContext;
use tessera::store::Store;
use tessera::sync::{
    index_repo, sync_paths, sync_repo, ChangeSet, IndexOptions, NoSearchSink, ResolutionOutcome, SyncResult,
};

use crate::support::temp_tree;

/// The file edited: a mid-sized one other files call into.
const EDITED: &str = "store/database/write_batch.rs";

fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).unwrap();
        }
    }
}

fn append(root: &Path, line: &str) {
    let path = root.join(EDITED);
    let mut body = std::fs::read_to_string(&path).unwrap();
    body.push_str(line);
    std::fs::write(path, body).unwrap();
}

fn report(label: &str, wall: f64, r: &SyncResult) {
    let t = r.extraction.timings;
    println!(
        "{label}: wall {:.1} ms; checked {}, modified {}, unchanged {}; scan and reconcile {:.1} ms, extract {:.1} ms, \
         write {:.1} ms, total {:.1} ms; {} nodes removed, {} written, {} edges reattached",
        wall * 1000.0,
        r.files_checked,
        r.modified.len(),
        r.unchanged,
        t.scan_ms,
        t.extract_ms,
        t.write_ms,
        t.total_ms,
        r.nodes_removed,
        r.extraction.nodes_created,
        r.edges_reattached
    );
}

#[test]
#[ignore = "a measurement: a cold build of src/ and two one-file syncs, run by hand in release"]
fn one_file_sync_of_src() {
    let tree = temp_tree("sync-measurement");
    let src = tree.root.join("src");
    copy_tree(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &src);
    let store = Store::open_writer(&tree.root.join("index.db")).unwrap();
    let began = Instant::now();
    let built = index_repo(&src, &store, &IndexOptions::default(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
    println!("cold build: {} files, {:.2} s", built.files_discovered, began.elapsed().as_secs_f64());

    append(&src, "\npub fn sync_measurement_probe() {}\n");
    let changes = ChangeSet { changed: vec![EDITED.into()], ..ChangeSet::default() };
    let began = Instant::now();
    let named = sync_paths(&src, &store, &changes, &IndexOptions::default(), &mut NoSearchSink, &mut |_| {}, None)
        .unwrap();
    report("sync_paths (one named file)", began.elapsed().as_secs_f64(), &named);
    assert_eq!(named.modified, [EDITED]);

    append(&src, "\npub fn sync_measurement_probe_two() {}\n");
    let began = Instant::now();
    let whole = sync_repo(&src, &store, &IndexOptions::default(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
    report("sync_repo (whole tree, one file changed)", began.elapsed().as_secs_f64(), &whole);
    assert_eq!(whole.modified, [EDITED]);
    assert_eq!(whole.unchanged + 1, whole.files_checked);

    let cold = Store::open_writer(&tree.root.join("cold.db")).unwrap();
    index_repo(&src, &cold, &IndexOptions::default(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
    let (synced, rebuilt) = (store.counts().unwrap(), cold.counts().unwrap());
    assert_eq!((synced.nodes, synced.edges, synced.files), (rebuilt.nodes, rebuilt.edges, rebuilt.files));

    // With a context, resolution runs over every pending reference the store holds (it keeps resolved ones
    // pending), so it is measured on its own: the step a one-file sync spends most on once a context is wired.
    let ctx = context_of(&src, &cold);
    let with_context = IndexOptions { context: Some(&ctx), ..IndexOptions::default() };
    append(&src, "\npub fn sync_measurement_probe_three() {}\n");
    let changes = ChangeSet { changed: vec![EDITED.into()], ..ChangeSet::default() };
    let began = Instant::now();
    let resolved = sync_paths(&src, &store, &changes, &with_context, &mut NoSearchSink, &mut |_| {}, None).unwrap();
    report("sync_paths (one named file, with a context)", began.elapsed().as_secs_f64(), &resolved);
    println!(
        "  resolution: {:.1} ms, {:?}",
        resolved.extraction.timings.resolve_ms, resolved.extraction.resolution
    );
    assert!(matches!(resolved.extraction.resolution, ResolutionOutcome::Ran { .. }));
}

/// An in-memory stand-in for the store-backed context: every node and file of `store`, read from `root`.
fn context_of(root: &Path, store: &Store) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    for file in store.all_files().unwrap() {
        for node in store.nodes_by_file(&file.path).unwrap() {
            ctx.add_node(node);
        }
        ctx.add_file(&file.path, &std::fs::read_to_string(root.join(&file.path)).unwrap_or_default());
    }
    ctx
}
