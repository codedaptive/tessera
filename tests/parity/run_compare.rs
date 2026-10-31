//! The harness's compare step, run by bin/compare.sh through
//! `make zone-test-one DIR=tests/parity CARGO_TEST_ARGS="harness_compare -- --ignored --nocapture"`.
//!
//! Ignored so the plain test run never needs two answer sets. Inputs come from the environment: `PARITY_LEFT`
//! (the reference set, the fork's goldens) and `PARITY_RIGHT` (the candidate set). It prints one entry per
//! difference and fails when there is any.

#[cfg(test)]
mod entry {
    use std::path::PathBuf;

    use crate::compare_answer_sets::compare_answer_sets;
    use crate::load_answer_set::load_answer_set;

    fn set_from(name: &str) -> crate::answer_set::AnswerSet {
        let dir = PathBuf::from(
            std::env::var(name).unwrap_or_else(|_| panic!("{name} is not set: run bin/compare.sh, not this test")),
        );
        load_answer_set(&dir).unwrap_or_else(|e| panic!("{name}={}: {e}", dir.display()))
    }

    #[test]
    #[ignore = "a harness step: bin/compare.sh sets PARITY_LEFT and PARITY_RIGHT"]
    fn harness_compare() {
        let left = set_from("PARITY_LEFT");
        let right = set_from("PARITY_RIGHT");
        let diffs = compare_answer_sets(&left, &right);
        for d in &diffs {
            println!("{d}");
        }
        println!("parity: {} left, {} right, {} differences", left.len(), right.len(), diffs.len());
        assert!(diffs.is_empty(), "{} differences (listed above)", diffs.len());
    }
}
