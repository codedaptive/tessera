//! The language-sample run's Rust step, run by bin/lang-harness.sh through
//! `make zone-test-one DIR=crates/tessera/tests/parity CARGO_TEST_ARGS="harness_lang -- --ignored --nocapture"`.
//!
//! Ignored so the plain test run never needs a harness run's files. `PARITY_OUTCOMES` names the run's outcome
//! file: one line per language, tab-separated `language`, `state`, `indexed_as`, `raw`, `out`, `subst`, `left`
//! (`-` when there is none). For an answered language it normalises `raw` into `out` (with the `subst`
//! substitutions) and judges the set (judge_lang_run) from its status answer: `status/json`, else the MCP
//! `status/text`. It checks correct/<language>.tsv when there is one, leaving unchecked (printed, not counted as a
//! problem) each entry whose answer the run's own `<out>/skipped.tsv` names. When `left` names a reference set it
//! compares the two folders with compare_answer_dirs, which reads both skipped.tsv files and excuses the R-1 list
//! (known-differences.tsv). It prints one line per finding, one per language and the summary, and fails when any
//! language failed.

#[cfg(test)]
mod entry {
    use std::collections::BTreeMap;
    use std::fs;
    use std::path::{Path, PathBuf};

    use crate::answer_key::AnswerKey;
    use crate::check_correct_answers::check_correct_answers;
    use crate::compare_answer_dirs::compare_answer_dirs;
    use crate::judge_lang_run::judge_lang_run;
    use crate::known_difference::KnownDifference;
    use crate::lang_outcome::LangOutcome;
    use crate::lang_summary::lang_summary;
    use crate::load_answer_set::load_answer_set;
    use crate::normalise_answer_dir::normalise_answer_dir;
    use crate::read_correct_answers::read_correct_answers;
    use crate::read_known_differences::read_known_differences;
    use crate::read_skipped::read_skipped;
    use crate::side_substitutions::side_substitutions;
    use crate::split_unchecked_correct::split_unchecked_correct;

    fn parity_dir() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity")
    }

    /// The run's own skip list, `<out>/skipped.tsv`; an absent file is an empty list.
    fn own_skipped(out: &str) -> Result<BTreeMap<AnswerKey, String>, String> {
        let path = Path::new(out).join("skipped.tsv");
        match fs::read_to_string(&path) {
            Ok(text) => read_skipped(&text).map_err(|e| format!("{}: {e}", path.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(BTreeMap::new()),
            Err(e) => Err(format!("{}: {e}", path.display())),
        }
    }

    /// Compares `out` with the reference set `left`, printing each known difference, difference (with its K-28
    /// tag on the heading) and skip; returns the number of differences.
    fn compare(lang: &str, left: &str, out: &str, known: &[KnownDifference]) -> Result<usize, String> {
        let outcome = compare_answer_dirs(Path::new(left), Path::new(out), known, lang)?;
        for (d, reason) in &outcome.known {
            println!("  {lang}: KNOWN ({reason}) {d}");
        }
        for (d, tag) in &outcome.differences {
            let text = d.to_string();
            match (tag, text.split_once('\n')) {
                (Some(tag), Some((heading, detail))) => println!("  {lang}: {heading} [{tag}]\n{detail}"),
                _ => println!("  {lang}: {text}"),
            }
        }
        for (key, reason) in &outcome.skipped {
            println!("  {lang}: SKIPPED {key} ({reason})");
        }
        Ok(outcome.differences.len())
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
        let status = ["json", "text"]
            .iter()
            .find_map(|query| set.get(&AnswerKey::new("status", query)))
            .map(String::as_str);
        let outcome = judge_lang_run("answered", status, indexed_as);
        if outcome != LangOutcome::Passed {
            return Ok(outcome);
        }
        let mut problems = 0;
        let correct = parity_dir().join(format!("correct/{lang}.tsv"));
        if correct.exists() {
            let entries =
                read_correct_answers(&fs::read_to_string(&correct).map_err(|e| e.to_string())?)?;
            let (entries, unchecked) = split_unchecked_correct(entries, &own_skipped(out)?);
            for (entry, reason) in &unchecked {
                println!("  {lang}: correct {} NOT CHECKED: {} skipped ({reason})", entry.id, entry.answer);
            }
            for failure in check_correct_answers(&entries, &set) {
                println!("  {lang}: {failure}");
                problems += 1;
            }
        }
        if left != "-" {
            problems += compare(lang, left, out, known)?;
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
