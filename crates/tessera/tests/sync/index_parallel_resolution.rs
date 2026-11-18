//! A cold build with parallel resolution enabled stores the same graph as the sequential driver.

use std::path::Path;

use ::index::{index_repo, IndexOptions, IndexPhase, IndexProgress, NoSearchSink, ResolutionOutcome};
use ::shared::{EdgeKind, ReferenceKind, UnresolvedReference};
use ::store::Store;

use crate::support::{temp_tree, write};

const CALLS_PER_FILE: usize = 200;
const FILES: usize = 760;

pub(super) fn fixture(root: &Path, files: usize) {
    for i in 0..files {
        let target = (i + 1) % files;
        let calls = format!("  target{target}();\n").repeat(CALLS_PER_FILE);
        let source = format!(
            "import {{ target{target} }} from './calls{target}';\n\
             export function target{i}(): void {{}}\n\
             export function caller{i}(): void {{\n{calls}}}\n"
        );
        write(root, &format!("web/calls{i}.ts"), &source);
    }
}

fn options(parallel: bool) -> IndexOptions<'static> {
    IndexOptions {
        indexed_at: Some(1_000),
        threads: 2,
        resolve_batch: 5_000,
        parallel_resolve: parallel,
        resolve_workers: Some(4),
        ..IndexOptions::default()
    }
}

pub(super) fn build(root: &Path, db: &Path, parallel: bool) -> (Store, usize, usize, usize, Vec<usize>) {
    let store = Store::open_writer(db).unwrap();
    let mut reports = Vec::new();
    let mut progress = |p: &IndexProgress| {
        if p.phase == IndexPhase::Resolving {
            reports.push(p.current);
        }
    };
    let result = index_repo(root, &store, &options(parallel), &mut NoSearchSink, &mut progress, None).unwrap();
    assert!(result.success, "{result:?}");
    let ResolutionOutcome::Ran(run) = &result.resolution else {
        panic!("resolution did not run: {:?}", result.resolution)
    };
    (store, result.references_stored, run.stats.total, run.edges, reports)
}

fn snapshot(store: &Store) -> Vec<String> {
    let mut kinds: Vec<ReferenceKind> = EdgeKind::ALL.iter().map(|kind| ReferenceKind::Edge(*kind)).collect();
    kinds.push(ReferenceKind::FunctionRef);
    let mut rows = Vec::new();
    for file in store.all_files().unwrap() {
        rows.push(format!("{file:?}"));
        let nodes = store.nodes_by_file(&file.path).unwrap();
        let ids: Vec<&str> = nodes.iter().map(|node| node.id.as_str()).collect();
        rows.extend(store.edges_out_of(&ids, &[]).unwrap().iter().map(|edge| format!("{edge:?}")));
        for node in nodes {
            rows.extend(store.references_from(&node.id, &kinds).unwrap().into_iter().map(|reference| {
                format!("{:?}", UnresolvedReference { row_id: None, ..reference })
            }));
            rows.push(format!("{node:?}"));
        }
    }
    rows.extend(store.pending_references_after(0, 1_000_000, None).unwrap().into_iter().map(|reference| {
        format!("pending {:?}", UnresolvedReference { row_id: None, ..reference })
    }));
    rows.sort();
    rows
}

#[test]
fn rit_parallel_cold_resolution_matches_the_sequential_graph_and_progress() {
    let tree = temp_tree("index-parallel-resolution");
    let root = tree.root.join("repo");
    fixture(&root, FILES);
    let pending = Store::open_writer(&tree.root.join("pending.db")).unwrap();
    let settings = IndexOptions { resolve: false, ..options(false) };
    let result = index_repo(&root, &pending, &settings, &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    let prerequisites = pending.pending_references_after(0, 1_000_000, Some(true)).unwrap().len();
    let other = pending.pending_references_after(0, 1_000_000, Some(false)).unwrap().len();
    // ParallelResolve::default().min_refs is 150,000 (fork resolver-pool.ts:59-66), the up-front pool gate.
    assert!(prerequisites + other >= 150_000, "pending: {prerequisites} + {other}");

    let (sequential, seq_stored, seq_total, seq_edges, _) = build(&root, &tree.root.join("sequential.db"), false);
    let (parallel, stored, total, edges, reports) = build(&root, &tree.root.join("parallel.db"), true);

    assert!(seq_edges > 0, "fixture must resolve cross-file calls");
    let caller = sequential.nodes_by_name("caller0").unwrap();
    let target = sequential.nodes_by_name("target1").unwrap();
    assert_eq!(caller.len(), 1);
    assert_eq!(target.len(), 1);
    assert!(sequential
        .edges_out(&caller[0].id, &[EdgeKind::Calls])
        .unwrap()
        .iter()
        .any(|edge| edge.target == target[0].id));
    assert_eq!(stored, seq_stored);
    assert_eq!(edges, seq_edges);
    assert_eq!(parallel.counts().unwrap(), sequential.counts().unwrap());
    assert_eq!(snapshot(&parallel), snapshot(&sequential));
    assert_eq!(reports.first(), Some(&0), "{reports:?}");
    assert!(reports.windows(2).all(|w| w[0] < w[1]), "{reports:?}");
    assert_eq!(total, seq_total);
    assert_eq!(reports.last(), Some(&seq_total), "{reports:?}");
}
