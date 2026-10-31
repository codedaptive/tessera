//! The harness's normalise step, run by bin/run-harness.sh through
//! `make zone-test-one DIR=tests/parity CARGO_TEST_ARGS="harness_normalise -- --ignored --nocapture"`.
//!
//! Ignored so the plain test run never needs a harness run's files. Inputs come from the environment:
//! `PARITY_RAW` (the raw answers), `PARITY_OUT` (the goldens folder to write) and `PARITY_SUBST` (the run's
//! substitutions file, read_substitutions's format).

#[cfg(test)]
mod entry {
    use std::fs;
    use std::path::PathBuf;

    use crate::normalise_answer_dir::normalise_answer_dir;
    use crate::read_substitutions::read_substitutions;

    fn var(name: &str) -> String {
        std::env::var(name).unwrap_or_else(|_| panic!("{name} is not set: run bin/run-harness.sh, not this test"))
    }

    #[test]
    #[ignore = "a harness step: bin/run-harness.sh sets PARITY_RAW, PARITY_OUT and PARITY_SUBST"]
    fn harness_normalise() {
        let raw = PathBuf::from(var("PARITY_RAW"));
        let out = PathBuf::from(var("PARITY_OUT"));
        let subst = fs::read_to_string(var("PARITY_SUBST")).expect("PARITY_SUBST is readable");
        let written = normalise_answer_dir(&raw, &out, &read_substitutions(&subst)).expect("normalise the raw answers");
        println!("parity: normalised {written} answers from {} into {}", raw.display(), out.display());
        assert!(written > 0, "no raw answers under {}", raw.display());
    }
}
