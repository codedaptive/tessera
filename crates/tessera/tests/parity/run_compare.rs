//! The recorded comparison step, invoked by bin/compare.sh through make.
//!
//! PARITY_LEFT and PARITY_RIGHT name the reference and candidate answer sets. PARITY_LANGUAGE defaults to corpus
//! for the R-1 list. Each side's skipped.tsv can explain a missing answer; an absent skip file means an empty list.
//! Optional PARITY_LEFT_CLI (unset or empty means none) names the fork's CLI goldens: a row the right set answers and
//! the left set does not, that is a row the left set skips or a row of a CLI-only tool (`cli_only.tsv`), is compared
//! with that set's answer instead (CLI to CLI). Any other missing left answer stays a difference (MCP to MCP).
//! `compare_answer_dirs` loads the sets and skips, classifies R-1 differences, and tags eligible remaining differences with K-28.
//! Optional PARITY_REPORT and PARITY_BURNDOWN retain evidence and tallies.
//! Ignored in ordinary tests because it needs real answer sets; any unlisted difference still fails the step.

#[cfg(test)]
mod entry {
    use std::path::{Path, PathBuf};

    use crate::append_burndown::append_burndown;
    use crate::compare_answer_dirs::compare_answer_dirs;
    use crate::burndown_row::burndown_row;
    use crate::parity_outcome::ParityOutcome;
    use crate::read_known_differences::read_known_differences;
    use crate::render_parity_report::render_parity_report;
    use crate::tally_tools::tally_tools;

    fn write_artifacts(outcome: &ParityOutcome) {
        let report = std::env::var_os("PARITY_REPORT");
        let burndown = std::env::var_os("PARITY_BURNDOWN");
        if report.is_none() && burndown.is_none() {
            return;
        }
        let date = std::process::Command::new("date").args(["-u", "+%Y-%m-%d"])
            .output().expect("UTC date");
        assert!(date.status.success(), "UTC date failed");
        let date = String::from_utf8(date.stdout).expect("UTC date is UTF-8");
        let commit = std::env::var("TESSERA_COMMIT").unwrap_or_else(|_| "unknown".into());
        if let Some(path) = report {
            std::fs::write(path, render_parity_report(outcome, date.trim(), &commit,
                std::env::var("CORPUS_COMMIT").ok().as_deref())).expect("write PARITY_REPORT");
        }
        if let Some(path) = burndown {
            append_burndown(Path::new(&path), &burndown_row(&tally_tools(outcome), date.trim(), &commit))
                .expect("append PARITY_BURNDOWN");
        }
    }

    #[test]
    #[ignore = "a harness step: bin/compare.sh sets PARITY_LEFT and PARITY_RIGHT"]
    fn harness_compare() {
        let left = PathBuf::from(std::env::var("PARITY_LEFT").unwrap_or_else(|_| {
            panic!("PARITY_LEFT is not set: run bin/compare.sh, not this test")
        }));
        let right = PathBuf::from(std::env::var("PARITY_RIGHT").unwrap_or_else(|_| {
            panic!("PARITY_RIGHT is not set: run bin/compare.sh, not this test")
        }));
        let language = std::env::var("PARITY_LANGUAGE").unwrap_or_else(|_| "corpus".into());
        let list = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity/known-differences.tsv");
        let known = read_known_differences(&std::fs::read_to_string(&list).expect("the R-1 list"))
            .expect("R-1 list");
        let left_cli = std::env::var_os("PARITY_LEFT_CLI").filter(|dir| !dir.is_empty()).map(PathBuf::from);
        let outcome = compare_answer_dirs(&left, &right, &known, &language, left_cli.as_deref())
            .unwrap_or_else(|e| panic!("{e}"));
        for (diff, reason) in &outcome.known {
            println!("KNOWN ({reason}) {diff}");
        }
        for (diff, tag) in &outcome.differences {
            match tag {
                Some(tag) => {
                    let text = diff.to_string();
                    let (heading, detail) = text.split_once('\n').expect("DIFFERS has both lines");
                    println!("{heading} [{tag}]\n{detail}");
                }
                None => println!("{diff}"),
            }
        }
        for (key, reason) in &outcome.skipped {
            println!("SKIPPED {key} ({reason})");
        }
        println!("parity: {} left, {} right, {} differences, {} known, {} skipped, {} K-28",
            outcome.left.len(), outcome.right.len(), outcome.differences.len(), outcome.known.len(),
            outcome.skipped.len(), outcome.differences.iter().filter(|(_, tag)| tag.is_some()).count());
        write_artifacts(&outcome);
        assert!(outcome.differences.is_empty(), "{} differences (listed above)", outcome.differences.len());
    }
}
