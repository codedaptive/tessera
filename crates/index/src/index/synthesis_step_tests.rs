use std::cell::Cell;
use std::collections::BTreeMap;

use ::resolve::store_driver::StoreResolution;
use ::store::{GraphCounts, StoreError};

use super::{new_index_result, synthesis_step, IndexResult, ResolutionOutcome};

fn resolved_result() -> IndexResult {
    let mut result = new_index_result(4, 1.0);
    let mut run = StoreResolution {
        counts: GraphCounts { edges: 10, ..GraphCounts::default() },
        ..StoreResolution::default()
    };
    run.stats.by_method.insert("existing".into(), 8);
    result.resolution = ResolutionOutcome::Ran(run);
    result.edges_created = 7;
    result.warnings.push("earlier warning".into());
    result
}

#[test]
fn successful_synthesis_updates_statistics_and_edge_delta_once() {
    let mut result = resolved_result();
    let calls = Cell::new(0);
    synthesis_step(&mut result, || {
        calls.set(calls.get() + 1);
        Ok((3, 12))
    });

    assert_eq!(calls.get(), 1);
    assert_eq!(result.edges_created, 9);
    assert_eq!(result.warnings, ["earlier warning"]);
    let ResolutionOutcome::Ran(run) = &result.resolution else {
        panic!("resolution did not remain Ran");
    };
    assert_eq!(
        run.stats.by_method,
        BTreeMap::from([("callback-synthesis".into(), 3), ("existing".into(), 8)])
    );
}

#[test]
fn written_count_is_independent_of_the_edge_delta() {
    let mut result = resolved_result();
    synthesis_step(&mut result, || Ok((5, 12)));

    assert_eq!(result.edges_created, 9);
    let ResolutionOutcome::Ran(run) = &result.resolution else {
        panic!("resolution did not remain Ran");
    };
    assert_eq!(run.stats.by_method.get("callback-synthesis"), Some(&5));
}

#[test]
fn falling_store_edge_count_saturates_the_delta_at_zero() {
    let mut result = resolved_result();
    synthesis_step(&mut result, || Ok((3, 8)));

    assert_eq!(result.edges_created, 7);
    let ResolutionOutcome::Ran(run) = &result.resolution else {
        panic!("resolution did not remain Ran");
    };
    assert_eq!(run.stats.by_method.get("callback-synthesis"), Some(&3));
}

#[test]
fn synthesis_error_adds_a_warning_without_failing_or_changing_resolution() {
    let mut result = resolved_result();
    result.success = true;
    let resolution_before = result.resolution.clone();
    synthesis_step(&mut result, || Err(StoreError::NoIndex { path: "x".into() }));

    assert!(result.success);
    assert_eq!(result.resolution, resolution_before);
    assert_eq!(result.edges_created, 7);
    assert_eq!(result.warnings.len(), 2);
    assert_eq!(result.warnings[0], "earlier warning");
    assert!(result.warnings[1].contains("callback synthesis"));
    assert!(result.warnings[1].contains(&StoreError::NoIndex { path: "x".into() }.to_string()));
}

#[test]
fn not_run_resolution_skips_synthesis_without_changing_result() {
    let mut result = new_index_result(4, 1.0);
    result.resolution = ResolutionOutcome::NotRun { reason: "disabled".into() };
    let before = result.clone();
    synthesis_step(&mut result, || panic!("synthesis must not run"));
    assert_eq!(result, before);
}

#[test]
fn failed_resolution_skips_synthesis_without_changing_result() {
    let mut result = new_index_result(4, 1.0);
    result.resolution = ResolutionOutcome::Failed { error: "resolution failed".into() };
    let before = result.clone();
    synthesis_step(&mut result, || panic!("synthesis must not run"));
    assert_eq!(result, before);
}
