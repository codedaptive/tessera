//! Two cold builds of the same tree give the same store: this repository's own `src/shared`, built twice on several
//! threads with one fixed clock, read back row by row.

use std::path::Path;

use tessera::store::Store;
use tessera::sync::{index_repo, IndexOptions, NoSearchSink};

use crate::support::temp_tree;

/// Everything a build stores, in a fixed order: file records, then per file its nodes and the edges out of them
/// (sorted, since the store returns edges in no particular order), then the pending references in row order.
fn snapshot(store: &Store) -> Vec<String> {
    let mut rows = Vec::new();
    for file in store.all_files().unwrap() {
        rows.push(format!("{file:?}"));
        let nodes = store.nodes_by_file(&file.path).unwrap();
        let ids: Vec<&str> = nodes.iter().map(|n| n.id.as_str()).collect();
        let mut edges: Vec<String> = store
            .edges_out_of(&ids, &[])
            .unwrap()
            .iter()
            .map(|e| format!("{e:?}"))
            .collect();
        edges.sort();
        rows.extend(nodes.iter().map(|n| format!("{n:?}")));
        rows.extend(edges);
    }
    let references = store.pending_references_after(0, 1_000_000, None).unwrap();
    rows.extend(references.iter().map(|r| format!("{r:?}")));
    rows
}

fn build(root: &Path, db: &Path) -> Store {
    let store = Store::open_writer(db).unwrap();
    let options = IndexOptions {
        threads: 4,
        window: 3,
        indexed_at: Some(1_700_000_000_000),
        ..IndexOptions::default()
    };
    let result = index_repo(root, &store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(result.success && result.files_indexed > 10, "{result:?}");
    store
}

#[test]
fn the_same_tree_built_twice_gives_the_same_store() {
    let tree = temp_tree("index-determinism");
    let shared = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/shared");
    let first = snapshot(&build(&shared, &tree.root.join("first.db")));
    let second = snapshot(&build(&shared, &tree.root.join("second.db")));
    assert!(first.len() > 100, "{} rows", first.len());
    assert_eq!(first.len(), second.len());
    for (a, b) in first.iter().zip(&second) {
        assert_eq!(a, b);
    }
}
