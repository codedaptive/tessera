//! The harness's compare step, run by bin/compare.sh through
//! `make zone-test-one DIR=tests/parity CARGO_TEST_ARGS="harness_compare -- --ignored --nocapture"`.
//!
//! Ignored so the plain test run never needs two answer sets. Inputs come from the environment: `PARITY_LEFT`
//! (the reference set, the fork's goldens) and `PARITY_RIGHT` (the candidate set); optional `PARITY_LANGUAGE`
//! names the set for the R-1 list (known-differences.tsv; default `corpus`, the mootx01-ce set). It prints one
//! entry per difference, a listed one as KNOWN with its reason, and fails when any difference is not listed.

#[cfg(test)]
mod entry {
    use std::path::{Path, PathBuf};

    use crate::compare_answer_sets::compare_answer_sets;
    use crate::load_answer_set::load_answer_set;
    use crate::read_known_differences::read_known_differences;
    use crate::split_known::split_known;

    fn set_from(name: &str) -> crate::answer_set::AnswerSet {
        let dir =
            PathBuf::from(std::env::var(name).unwrap_or_else(|_| {
                panic!("{name} is not set: run bin/compare.sh, not this test")
            }));
        load_answer_set(&dir).unwrap_or_else(|e| panic!("{name}={}: {e}", dir.display()))
    }

    #[test]
    #[ignore = "a harness step: bin/compare.sh sets PARITY_LEFT and PARITY_RIGHT"]
    fn harness_compare() {
        let left = set_from("PARITY_LEFT");
        let right = set_from("PARITY_RIGHT");
        let language = std::env::var("PARITY_LANGUAGE").unwrap_or_else(|_| "corpus".into());
        let list = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity/known-differences.tsv");
        let known = read_known_differences(&std::fs::read_to_string(&list).expect("the R-1 list"))
            .expect("R-1 list");
        let (diffs, excused) = split_known(compare_answer_sets(&left, &right), &known, &language);
        for (d, reason) in &excused {
            println!("KNOWN ({reason}) {d}");
        }
        for d in &diffs {
            println!("{d}");
        }
        println!(
            "parity: {} left, {} right, {} differences, {} known",
            left.len(),
            right.len(),
            diffs.len(),
            excused.len()
        );
        assert!(
            diffs.is_empty(),
            "{} differences (listed above)",
            diffs.len()
        );
    }
}
