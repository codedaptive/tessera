use std::path::Path;

use crate::sync::git::test_dir::TestDir;

use super::index_test_support::{empty_result, store_in, write};
use super::resolve_step::resolve_step;
use super::{index_repo, IndexOptions, IndexPhase, IndexProgress, IndexResult, ResolutionOutcome};
use crate::resolve::store_context::StoreContext;
use crate::resolve::synthesis::{synth_passes, synthesize_store};
use crate::shared::EdgeKind;
use crate::store::{Store, StoreError};
use crate::sync::git::fake_git::temp_dir;
use crate::sync::NoSearchSink;

/// A TypeScript project whose `run` calls `helper` through an import and calls `ghost`, which nothing defines,
/// built into a store with resolution off: its references are pending. Returns the root, the store and the build's
/// result.
fn unresolved(name: &str) -> (TestDir, Store, IndexResult) {
    let dir = temp_dir(name);
    let root = dir.join("project");
    write(&root, "a.ts", "import { helper } from './u';\nexport function run() {\n  helper();\n  ghost();\n}\n");
    write(&root, "u.ts", "export function helper() {}\n");
    let store = Store::open_writer(&dir.join("index.db")).unwrap();
    let options = IndexOptions { resolve: false, ..IndexOptions::default() };
    let result = index_repo(&root, &store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(store.counts().unwrap().pending_references >= 2, "{result:?}");
    (dir.subdir("project"), store, result)
}

fn step(store: &Store, root: &Path, options: &IndexOptions, result: &mut IndexResult) -> (ResolutionOutcome, Vec<IndexProgress>) {
    let mut reports = Vec::new();
    let outcome = resolve_step(store, root, options, result, &mut |p| reports.push(p.clone()), None);
    (outcome, reports)
}

fn step_with_synthesizer(
    store: &Store,
    root: &Path,
    options: &IndexOptions,
    result: &mut IndexResult,
    synthesize: fn(&Store, &StoreContext<'_>) -> Result<usize, StoreError>,
) -> (ResolutionOutcome, Vec<IndexProgress>) {
    let mut reports = Vec::new();
    let outcome = resolve_step(store, root, options, result, &mut |p| reports.push(p.clone()), Some(synthesize));
    (outcome, reports)
}

fn assert_linking_reports(reports: &[IndexProgress], completed: bool) {
    let steps = synth_passes().len() + 4;
    let linking = if completed { 2 } else { 1 };
    assert!(reports.len() > linking, "{reports:?}");
    let (resolving, tail) = reports.split_at(reports.len() - linking);
    assert!(resolving.iter().all(|p| p.phase == IndexPhase::Resolving), "{reports:?}");
    assert_eq!(tail[0], IndexProgress { phase: IndexPhase::Linking, current: 0, total: steps, current_file: None });
    if completed {
        assert_eq!(tail[1], IndexProgress { phase: IndexPhase::Linking, current: steps, total: steps, current_file: None });
    }
}

fn synth_error(_: &Store, _: &StoreContext<'_>) -> Result<usize, StoreError> {
    Err(StoreError::ReadOnly)
}

fn synth_panic(_: &Store, _: &StoreContext<'_>) -> Result<usize, StoreError> {
    panic!("synthesis must not run after a resolution error")
}

fn synth_seventeen(_: &Store, _: &StoreContext<'_>) -> Result<usize, StoreError> {
    Ok(17)
}

fn synth_zero(_: &Store, _: &StoreContext<'_>) -> Result<usize, StoreError> {
    Ok(0)
}

thread_local! {
    static LINKING_EVENTS: std::cell::RefCell<Vec<&'static str>> = const { std::cell::RefCell::new(Vec::new()) };
}

fn synth_record_call(_: &Store, _: &StoreContext<'_>) -> Result<usize, StoreError> {
    LINKING_EVENTS.with(|events| events.borrow_mut().push("synthesize"));
    Ok(0)
}

#[test]
fn linking_reports_bracket_the_synthesizer_call() {
    let (root, store, mut result) = unresolved("resolve-step-linking-order");
    LINKING_EVENTS.with(|events| events.borrow_mut().clear());
    let outcome = resolve_step(
        &store, &root, &IndexOptions::default(), &mut result,
        &mut |p| {
            if p.phase == IndexPhase::Linking {
                LINKING_EVENTS.with(|events| events.borrow_mut().push(if p.current == 0 { "start" } else { "end" }));
            }
        },
        Some(synth_record_call),
    );
    assert!(matches!(outcome, ResolutionOutcome::Ran(_)), "{outcome:?}");
    LINKING_EVENTS.with(|events| assert_eq!(&*events.borrow(), &["start", "synthesize", "end"]));
}

#[test]
fn turned_off_it_does_not_run_and_says_so() {
    let (dir, store) = store_in("resolve-step-off");
    let options = IndexOptions { resolve: false, ..IndexOptions::default() };
    let (outcome, reports) = step(&store, &dir, &options, &mut empty_result());
    let ResolutionOutcome::NotRun { reason } = outcome else {
        panic!("ran: {outcome:?}")
    };
    assert!(reason.contains("IndexOptions::resolve"), "{reason}");
    assert!(reports.is_empty());
}

#[test]
fn a_cancelled_build_does_not_resolve() {
    let (dir, store) = store_in("resolve-step-cancelled");
    let mut result = empty_result();
    result.cancelled = true;
    let (outcome, reports) = step(&store, &dir, &IndexOptions::default(), &mut result);
    assert_eq!(
        outcome,
        ResolutionOutcome::NotRun {
            reason: "the build was cancelled before resolution".into()
        }
    );
    assert!(reports.is_empty());
}

#[test]
fn not_run_with_a_synthesizer_reports_no_linking() {
    let (dir, store) = store_in("resolve-step-not-run-synthesis");
    let mut cancelled = empty_result();
    cancelled.cancelled = true;
    let mut disabled = empty_result();
    let off = IndexOptions { resolve: false, ..IndexOptions::default() };
    for (options, result) in [(&IndexOptions::default(), &mut cancelled), (&off, &mut disabled)] {
        let (outcome, reports) = step_with_synthesizer(&store, &dir, options, result, synth_panic);
        assert!(matches!(outcome, ResolutionOutcome::NotRun { .. }), "{outcome:?}");
        assert!(reports.is_empty(), "{reports:?}");
    }
}

#[test]
fn it_resolves_over_the_store_writes_the_edges_and_leaves_only_the_failures_parked() {
    let (root, store, mut result) = unresolved("resolve-step-ran");
    let edges_before = result.edges_created;
    let options = IndexOptions { resolve_batch: 1, ..IndexOptions::default() };
    let (outcome, reports) = step(&store, &root, &options, &mut result);
    let ResolutionOutcome::Ran(run) = outcome else {
        panic!("{outcome:?}")
    };
    assert_eq!(run.stats.total, result.references_stored);
    assert_eq!((run.deleted, run.parked), (run.stats.resolved, run.stats.unresolved));
    assert!(run.parked >= 1, "the call to ghost is parked: {run:?}");
    assert_eq!(run.counts.pending_references, 0);
    assert_eq!(result.edges_created, edges_before + run.edges);
    let run_fn = &store.nodes_by_name("run").unwrap()[0];
    let helper = &store.nodes_by_name("helper").unwrap()[0];
    let calls = store.edges_out(&run_fn.id, &[EdgeKind::Calls]).unwrap();
    assert!(calls.iter().any(|e| e.target == helper.id), "{calls:?}");
    // One report before the run, then one after each batch of one reference: the references tried so far.
    let currents: Vec<usize> = reports.iter().map(|p| p.current).collect();
    assert!(run.stats.total >= 2, "{run:?}");
    assert_eq!(currents, (0..=run.stats.total).collect::<Vec<_>>());
    assert!(reports.iter().all(|p| p.phase == IndexPhase::Resolving && p.total == result.references_stored));
}

#[test]
fn a_store_error_is_a_failed_resolution_not_an_empty_one() {
    let (root, writer, mut result) = unresolved("resolve-step-fails");
    let pending = writer.counts().unwrap().pending_references;
    let reader = Store::open_reader(writer.path()).unwrap();
    let (outcome, _) = step(&reader, &root, &IndexOptions::default(), &mut result);
    let ResolutionOutcome::Failed { error } = outcome else {
        panic!("{outcome:?}")
    };
    assert!(error.contains("opened for reading"), "{error}");
    assert_eq!(writer.counts().unwrap().pending_references, pending, "nothing was resolved away");
}

#[test]
fn synthesis_after_resolution_counts_real_interface_edges() {
    let dir = temp_dir("resolve-step-synthesis");
    let root = dir.join("project");
    write(&root, "lib.rs", "pub union Reg { pub raw: u32 }\n\
         pub struct Ctl { pub n: u32 }\n\
         pub trait Describe { fn describe(&self) -> String; }\n\
         impl Describe for Reg { fn describe(&self) -> String { \"reg\".into() } }\n\
         impl Describe for Ctl { fn describe(&self) -> String { \"ctl\".into() } }\n");
    let store = Store::open_writer(&dir.join("index.db")).unwrap();
    let mut result = index_repo(
        &root, &store, &IndexOptions { resolve: false, ..IndexOptions::default() },
        &mut NoSearchSink, &mut |_| {}, None,
    ).unwrap();
    let edges_before = result.edges_created;
    let (outcome, reports) = step_with_synthesizer(
        &store, &root, &IndexOptions::default(), &mut result, synthesize_store,
    );
    let ResolutionOutcome::Ran(run) = outcome else { panic!("{outcome:?}") };
    let n = run.stats.by_method["callback-synthesis"];
    assert!(n > 0, "{run:?}");
    assert_eq!(result.edges_created, edges_before + run.edges + n);
    assert_linking_reports(&reports, true);
}

#[test]
fn synthesis_error_is_ignored_after_successful_resolution() {
    let (root, store, mut result) = unresolved("resolve-step-synth-error");
    let edges_before = result.edges_created;
    let (outcome, reports) = step_with_synthesizer(&store, &root, &IndexOptions::default(), &mut result, synth_error);
    let ResolutionOutcome::Ran(run) = outcome else { panic!("{outcome:?}") };
    assert!(!run.stats.by_method.contains_key("callback-synthesis"));
    assert_eq!(result.edges_created, edges_before + run.edges);
    assert_linking_reports(&reports, false);
}

#[test]
fn no_synthesizer_leaves_the_synthesis_key_absent() {
    let (root, store, mut result) = unresolved("resolve-step-no-synthesis");
    let edges_before = result.edges_created;
    let (outcome, reports) = step(&store, &root, &IndexOptions::default(), &mut result);
    let ResolutionOutcome::Ran(run) = outcome else { panic!("{outcome:?}") };
    assert!(!run.stats.by_method.contains_key("callback-synthesis"));
    assert_eq!(result.edges_created, edges_before + run.edges);
    assert!(reports.iter().all(|p| p.phase != IndexPhase::Linking), "{reports:?}");
}

#[test]
fn failed_resolution_never_calls_the_synthesizer() {
    let (root, writer, mut result) = unresolved("resolve-step-failed-no-synthesis");
    let reader = Store::open_reader(writer.path()).unwrap();
    let (outcome, reports) = step_with_synthesizer(&reader, &root, &IndexOptions::default(), &mut result, synth_panic);
    assert!(matches!(outcome, ResolutionOutcome::Failed { .. }), "{outcome:?}");
    assert!(reports.iter().all(|p| p.phase != IndexPhase::Linking), "{reports:?}");
}

#[test]
fn synthesis_count_is_used_as_returned_even_without_written_edges() {
    let (root, store, mut result) = unresolved("resolve-step-synth-count");
    let edges_before = result.edges_created;
    let (outcome, reports) = step_with_synthesizer(&store, &root, &IndexOptions::default(), &mut result, synth_seventeen);
    let ResolutionOutcome::Ran(run) = outcome else { panic!("{outcome:?}") };
    assert_eq!(run.stats.by_method.get("callback-synthesis"), Some(&17));
    assert_eq!(result.edges_created, edges_before + run.edges + 17);
    assert_linking_reports(&reports, true);
}

#[test]
fn successful_zero_synthesis_still_records_the_key() {
    let (root, store, mut result) = unresolved("resolve-step-synth-zero");
    let edges_before = result.edges_created;
    let (outcome, _) = step_with_synthesizer(&store, &root, &IndexOptions::default(), &mut result, synth_zero);
    let ResolutionOutcome::Ran(run) = outcome else { panic!("{outcome:?}") };
    assert_eq!(run.stats.by_method.get("callback-synthesis"), Some(&0));
    assert_eq!(result.edges_created, edges_before + run.edges);
}
