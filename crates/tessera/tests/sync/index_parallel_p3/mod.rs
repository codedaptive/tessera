//! P3 contracts across index's cold writes, resolve's pooled/sequential drivers and the real Store.
//! Fork 4fdda779 resolver-pool.ts:47–66 and resolution/index.ts:2824–3079; P3 handback cases 1–4.

use std::path::Path;

use ::index::{index_repo, IndexOptions, NoSearchSink, ResolutionOutcome};
use ::resolve::store_driver::{
    resolve_store_references_parallel, resolve_store_references_with_progress, ParallelResolve,
    StoreResolution,
};
use ::resolve_base::{import_resolver::JsImportResolver, store_context::StoreContext};
use ::shared::EdgeKind;
use ::store::Store;

use super::{references_left, snapshot, swift_hierarchy, targets};
use crate::support::temp_tree;

const BATCH: usize = 1_000;

/// Cold writes are identical for either driver; forcing min_refs uses the public resolver API, not process env.
fn build(
    root: &Path,
    db: &Path,
    workers: Option<usize>,
    batch: usize,
) -> (Store, StoreResolution, usize, Vec<usize>) {
    let store = Store::open_writer(db).unwrap();
    let options = IndexOptions {
        indexed_at: Some(1_000),
        threads: 2,
        resolve: false,
        parallel_resolve: false,
        resolve_workers: Some(0),
        ..IndexOptions::default()
    };
    let indexed = index_repo(root, &store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(
        indexed.success && matches!(indexed.resolution, ResolutionOutcome::NotRun { .. }),
        "{indexed:?}"
    );
    let prerequisites = store
        .pending_references_after(0, 1_000_000, Some(true))
        .unwrap()
        .len();
    let other = store
        .pending_references_after(0, 1_000_000, Some(false))
        .unwrap()
        .len();
    assert!(
        prerequisites > BATCH && other > BATCH,
        "both passes must cross batch1000: {prerequisites}/{other}"
    );

    let mut reports = Vec::new();
    let mut report = |n| reports.push(n);
    let run = match workers {
        Some(workers) => resolve_store_references_parallel(
            &store,
            root,
            ParallelResolve {
                workers,
                chunk: 500,
                min_refs: 0,
            },
            batch,
            &mut report,
        ),
        None => {
            let ctx = StoreContext::new(&store, root);
            let imports = JsImportResolver::new();
            let result = resolve_store_references_with_progress(
                &store,
                &ctx,
                Some(&imports),
                batch,
                &mut report,
            );
            assert!(ctx.take_error().is_none());
            result
        }
    }
    .unwrap();
    assert!(run.edges > 0, "{run:?}");
    assert_eq!(run.stats.total, prerequisites + other);
    assert_eq!(run.counts.pending_references, 0);
    assert_eq!(reports.last(), Some(&run.stats.total));
    assert!(reports.windows(2).all(|w| w[0] < w[1]), "{reports:?}");
    assert!(targets(&store, "run0", EdgeKind::Calls).contains(&"helper13".to_string()));
    (store, run, prerequisites, reports)
}

#[test]
fn rit_index_resolve_store_forced_pool_cold_builds_are_deterministic() {
    let tree = temp_tree("parallel-p3-determinism");
    let root = tree.root.join("repo");
    swift_hierarchy(&root, 300);
    let (first, first_run, _, _) = build(&root, &tree.root.join("first.db"), Some(4), BATCH);
    let (second, second_run, _, _) = build(&root, &tree.root.join("second.db"), Some(4), BATCH);

    assert_eq!(snapshot(&first), snapshot(&second));
    assert_eq!(references_left(&first), references_left(&second));
    assert_eq!(first_run, second_run);
    assert_eq!(first.counts().unwrap(), second.counts().unwrap());
}

#[test]
fn rit_index_resolve_store_pooled_batch_boundaries_preserve_the_swift_graph() {
    let tree = temp_tree("parallel-p3-batch-boundaries");
    let root = tree.root.join("repo");
    swift_hierarchy(&root, 300);
    let (one, one_run, _, _) = build(&root, &tree.root.join("one.db"), None, 1_000_000);
    let (batched, run, prerequisites, reports) =
        build(&root, &tree.root.join("batched.db"), Some(4), BATCH);

    assert!(
        reports.contains(&BATCH),
        "the prerequisite pass crosses a batch: {reports:?}"
    );
    assert!(
        reports.contains(&(prerequisites + BATCH)),
        "the second pass crosses a batch: {reports:?}"
    );
    assert_eq!(snapshot(&batched), snapshot(&one));
    assert_eq!(references_left(&batched), references_left(&one));
    assert_eq!(run, one_run);
    assert_eq!(batched.counts().unwrap(), one.counts().unwrap());
}

#[test]
fn rit_index_resolve_store_pooled_progress_strictly_rises_with_gaps_at_most_100() {
    let tree = temp_tree("parallel-p3-index-progress");
    let root = tree.root.join("repo");
    // This existing fixture makes 152,000 Calls alone, above the index adapter's default 150,000 gate.
    crate::index_parallel_resolution::fixture(&root, 760);
    let (store, stored, total, edges, reports) =
        crate::index_parallel_resolution::build(&root, &tree.root.join("pooled.db"), true);

    assert!(
        stored >= 152_000,
        "the pool's upfront threshold must be reached: {stored}"
    );
    assert!(
        total >= 152_000 && edges > 0,
        "tried {total}, wrote {edges}"
    );
    assert_eq!(store.counts().unwrap().pending_references, 0);
    assert_eq!(reports.first(), Some(&0), "{reports:?}");
    assert!(reports.windows(2).all(|w| w[0] < w[1]), "{reports:?}");
    assert!(
        reports.windows(2).all(|w| w[1] - w[0] <= 100),
        "{reports:?}"
    );
    assert_eq!(reports.last(), Some(&total), "{reports:?}");
}

#[test]
fn rit_index_resolve_store_one_worker_equals_the_sequential_driver() {
    let tree = temp_tree("parallel-p3-one-worker");
    let root = tree.root.join("repo");
    swift_hierarchy(&root, 300);
    let (sequential, sequential_run, _, sequential_reports) =
        build(&root, &tree.root.join("sequential.db"), None, BATCH);
    let (one, one_run, _, reports) = build(&root, &tree.root.join("one-worker.db"), Some(1), BATCH);

    assert_eq!(snapshot(&one), snapshot(&sequential));
    assert_eq!(references_left(&one), references_left(&sequential));
    assert_eq!(one_run, sequential_run);
    assert_eq!(reports, sequential_reports);
    assert_eq!(one.counts().unwrap(), sequential.counts().unwrap());
}
