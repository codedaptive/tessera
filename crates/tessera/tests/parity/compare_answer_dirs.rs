//! Compare two answer directories with their skip lists and known differences.
use std::collections::BTreeMap;
use std::path::Path;

use crate::answer_key::AnswerKey;
use crate::build_parity_outcome::build_parity_outcome;
use crate::known_difference::KnownDifference;
use crate::load_answer_set::load_answer_set;
use crate::parity_outcome::ParityOutcome;
use crate::read_skipped::read_skipped;

pub fn compare_answer_dirs(
    left: &Path,
    right: &Path,
    known: &[KnownDifference],
    language: &str,
) -> Result<ParityOutcome, String> {
    let left_set = load_answer_set(left).map_err(|e| format!("{}: {e}", left.display()))?;
    let right_set = load_answer_set(right).map_err(|e| format!("{}: {e}", right.display()))?;
    let left_skips = skipped_from(left)?;
    let right_skips = skipped_from(right)?;
    Ok(build_parity_outcome(
        left_set, right_set, known, language, &left_skips, &right_skips,
    ))
}

fn skipped_from(dir: &Path) -> Result<BTreeMap<AnswerKey, String>, String> {
    let path = dir.join("skipped.tsv");
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    read_skipped(&text).map_err(|e| format!("{}: {e}", path.display()))
}
