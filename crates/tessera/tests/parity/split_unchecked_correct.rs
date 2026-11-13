//! Set aside the correct answers a run could not check because it skipped their query.
use std::collections::BTreeMap;

use crate::answer_key::AnswerKey;
use crate::correct_answer::CorrectAnswer;

/// Splits `entries` into those to check and those whose `answer` the run's skip list names, each of the latter
/// with the skip's reason. Both lists keep entry order. A skipped query has no answer to check, which is not the
/// same as an answer that lacks the fact.
pub fn split_unchecked_correct(
    entries: Vec<CorrectAnswer>,
    skipped: &BTreeMap<AnswerKey, String>,
) -> (Vec<CorrectAnswer>, Vec<(CorrectAnswer, String)>) {
    let mut checked = Vec::new();
    let mut unchecked = Vec::new();
    for entry in entries {
        match skipped.get(&entry.answer) {
            Some(reason) => unchecked.push((entry, reason.clone())),
            None => checked.push(entry),
        }
    }
    (checked, unchecked)
}
