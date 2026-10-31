use super::index_test_support::{empty_result, store_in};
use super::resolve_step::resolve_step;
use super::{IndexOptions, IndexPhase, IndexProgress, ResolutionOutcome};
use crate::resolve::context::MemoryContext;

#[test]
fn without_a_context_it_does_not_run_and_names_what_is_missing() {
    let (_dir, store) = store_in("resolve-step-none");
    let mut result = empty_result();
    let outcome = resolve_step(&store, &IndexOptions::default(), &mut result, &mut |_| {
        panic!("no report")
    })
    .unwrap();
    let ResolutionOutcome::NotRun { reason } = outcome else {
        panic!("ran")
    };
    assert!(reason.contains("resolve-store-context"), "{reason}");
}

#[test]
fn a_cancelled_build_does_not_resolve_even_with_a_context() {
    let (_dir, store) = store_in("resolve-step-cancelled");
    let ctx = MemoryContext::default();
    let options = IndexOptions {
        context: Some(&ctx),
        ..IndexOptions::default()
    };
    let mut result = empty_result();
    result.cancelled = true;
    let outcome = resolve_step(&store, &options, &mut result, &mut |_| panic!("no report")).unwrap();
    assert_eq!(
        outcome,
        ResolutionOutcome::NotRun {
            reason: "the build was cancelled before resolution".into()
        }
    );
}

#[test]
fn with_a_context_it_runs_and_times_itself() {
    let (_dir, store) = store_in("resolve-step-ran");
    let ctx = MemoryContext::default();
    let options = IndexOptions {
        context: Some(&ctx),
        resolve_batch: 10,
        ..IndexOptions::default()
    };
    let mut result = empty_result();
    let mut reports: Vec<IndexProgress> = Vec::new();
    let outcome = resolve_step(&store, &options, &mut result, &mut |p| reports.push(p.clone())).unwrap();
    assert_eq!(
        outcome,
        ResolutionOutcome::Ran {
            references: 0,
            resolved: 0,
            unresolved: 0,
            edges: 0
        }
    );
    assert!(reports.iter().all(|p| p.phase == IndexPhase::Resolving));
    assert!(result.timings.resolve_ms >= 0.0);
}
