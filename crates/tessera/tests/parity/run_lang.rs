//! The language-sample run's Rust step, run by bin/lang-harness.sh through
//! `make zone-test-one DIR=crates/tessera/tests/parity CARGO_TEST_ARGS="harness_lang -- --ignored --nocapture"`.
//!
//! Ignored so the plain test run never needs a harness run's files. `PARITY_OUTCOMES` names the run's outcome
//! file: one line per language, tab-separated `language`, `state`, `indexed_as`, `raw`, `out`, `subst`, `left`
//! (`-` when there is none). For an answered language it normalises `raw` into `out` (with the `subst`
//! substitutions), judges the set (judge_lang_run), checks correct/<language>.tsv when there is one, and when
//! `left` names a reference set compares `out` with it, excusing the R-1 list (known-differences.tsv). It prints
//! one line per language and the summary, and fails when any language failed.

#[cfg(test)]
mod entry {
    use std::fs;
    use std::path::{Path, PathBuf};

    use crate::check_correct_answers::check_correct_answers;
    use crate::compare_answer_sets::compare_answer_sets;
    use crate::judge_lang_run::judge_lang_run;
    use crate::known_difference::KnownDifference;
    use crate::lang_outcome::LangOutcome;
    use crate::lang_summary::lang_summary;
    use crate::load_answer_set::load_answer_set;
    use crate::normalise_answer_dir::normalise_answer_dir;
    use crate::read_correct_answers::read_correct_answers;
    use crate::read_known_differences::read_known_differences;
    use crate::side_substitutions::side_substitutions;
    use crate::split_known::split_known;

    fn parity_dir() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity")
    }

    /// One answered language: normalise, judge, check the correct answers, compare. Prints each finding.
    fn answered(f: &[&str], known: &[KnownDifference]) -> Result<LangOutcome, String> {
        let (lang, indexed_as, raw, out, subst, left) = (f[0], f[2], f[3], f[4], f[5], f[6]);
        let side = std::env::var("PARITY_SIDE").unwrap_or_else(|_| "fork".into());
        let subst_text = fs::read_to_string(subst).map_err(|e| format!("{subst}: {e}"))?;
        let subs = side_substitutions(&subst_text, &side)?;
        normalise_answer_dir(Path::new(raw), Path::new(out), &subs)
            .map_err(|e| format!("normalise {raw}: {e}"))?;
        let set = load_answer_set(Path::new(out)).map_err(|e| format!("{out}: {e}"))?;
        let status = set
            .iter()
            .find(|(k, _)| k.tool == "status" && k.query == "json")
            .map(|(_, t)| t.as_str());
        let outcome = judge_lang_run("answered", status, indexed_as);
        if outcome != LangOutcome::Passed {
            return Ok(outcome);
        }
        let mut problems = 0;
        let correct = parity_dir().join(format!("correct/{lang}.tsv"));
        if correct.exists() {
            let entries =
                read_correct_answers(&fs::read_to_string(&correct).map_err(|e| e.to_string())?)?;
            for failure in check_correct_answers(&entries, &set) {
                println!("  {lang}: {failure}");
                problems += 1;
            }
        }
        if left != "-" {
            let reference = load_answer_set(Path::new(left)).map_err(|e| format!("{left}: {e}"))?;
            let (failures, excused) =
                split_known(compare_answer_sets(&reference, &set), known, lang);
            for (d, reason) in &excused {
                println!("  {lang}: KNOWN ({reason}) {d}");
            }
            for d in &failures {
                println!("  {lang}: {d}");
            }
            problems += failures.len();
        }
        Ok(if problems == 0 {
            outcome
        } else {
            LangOutcome::Failed(format!("{problems} problems (listed above)"))
        })
    }

    #[test]
    #[ignore = "a harness step: bin/lang-harness.sh sets PARITY_OUTCOMES"]
    fn harness_lang() {
        let path = std::env::var("PARITY_OUTCOMES")
            .expect("PARITY_OUTCOMES is not set: run bin/lang-harness.sh");
        let known_text =
            fs::read_to_string(parity_dir().join("known-differences.tsv")).expect("the R-1 list");
        let known = read_known_differences(&known_text).expect("a well-formed R-1 list");
        let mut outcomes = Vec::new();
        for line in fs::read_to_string(&path)
            .expect("the outcome file")
            .lines()
            .filter(|l| !l.is_empty())
        {
            let f: Vec<&str> = line.split('\t').collect();
            assert_eq!(f.len(), 7, "outcome line '{line}': want 7 fields");
            let outcome = match f[1] {
                "answered" => answered(&f, &known).unwrap_or_else(LangOutcome::Failed),
                state => judge_lang_run(state, None, f[2]),
            };
            println!("lang {}: {outcome}", f[0]);
            outcomes.push(outcome);
        }
        let summary = lang_summary(&outcomes);
        println!("{summary}");
        assert!(
            !outcomes.iter().any(|o| matches!(o, LangOutcome::Failed(_))),
            "{summary}"
        );
    }
}
