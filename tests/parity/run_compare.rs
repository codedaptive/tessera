//! The recorded comparison step, invoked by bin/compare.sh through make.
//!
//! PARITY_LEFT and PARITY_RIGHT name the reference and candidate answer sets. PARITY_LANGUAGE defaults to corpus
//! for the R-1 list. Missing candidate answers listed in skipped.tsv are SKIPPED, and K-28 tags label remaining
//! differences without excusing them. Optional PARITY_REPORT and PARITY_BURNDOWN retain evidence and tallies.
//! Ignored in ordinary tests because it needs real answer sets; any unlisted difference still fails the step.

#[cfg(test)]
mod entry {
    use std::path::{Path, PathBuf};

    use crate::append_burndown::append_burndown;
    use crate::burndown_row::burndown_row;
    use crate::compare_answer_sets::compare_answer_sets;
    use crate::k28_tag::k28_tag;
    use crate::load_answer_set::load_answer_set;
    use crate::parity_outcome::ParityOutcome;
    use crate::read_known_differences::read_known_differences;
    use crate::read_skipped::read_skipped;
    use crate::render_parity_report::render_parity_report;
    use crate::split_known::split_known;
    use crate::split_skipped::split_skipped;
    use crate::tally_tools::tally_tools;

    fn set_from(name: &str) -> crate::answer_set::AnswerSet {
        let dir = PathBuf::from(std::env::var(name).unwrap_or_else(|_| {
            panic!("{name} is not set: run bin/compare.sh, not this test")
        }));
        load_answer_set(&dir).unwrap_or_else(|e| panic!("{name}={}: {e}", dir.display()))
    }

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
        let left = set_from("PARITY_LEFT");
        let right = set_from("PARITY_RIGHT");
        let language = std::env::var("PARITY_LANGUAGE").unwrap_or_else(|_| "corpus".into());
        let list = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity/known-differences.tsv");
        let known = read_known_differences(&std::fs::read_to_string(&list).expect("the R-1 list"))
            .expect("R-1 list");
        let skip_path = PathBuf::from(std::env::var_os("PARITY_RIGHT").expect("PARITY_RIGHT"))
            .join("skipped.tsv");
        let skip_text = match std::fs::read_to_string(&skip_path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(e) => panic!("{}: {e}", skip_path.display()),
        };
        let (diffs, known) = split_known(compare_answer_sets(&left, &right), &known, &language);
        let (diffs, skipped) = split_skipped(diffs, &read_skipped(&skip_text).expect("skipped.tsv"));
        let differences = diffs.into_iter().map(|diff| {
            let tag = k28_tag(&diff, &left, &right);
            (diff, tag)
        }).collect();
        let outcome = ParityOutcome { left, right, differences, known, skipped };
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
