//! Compare two answer directories with their skip lists and known differences.
use std::path::Path;

use crate::build_parity_outcome::build_parity_outcome;
use crate::known_difference::KnownDifference;
use crate::load_answer_set::load_answer_set;
use crate::parity_outcome::ParityOutcome;
use crate::skipped_from::skipped_from;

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
