//! Fill the reference's CLI-only gaps from the fork's CLI goldens, so rows the fork answers only through its CLI are
//! still compared with Tessera's answers.
//!
//! The left set (the fork's MCP goldens) has no answer for a CLI-only row, whether or not its skipped.tsv names it.
//! A key is filled when the left set lacks an answer, the right set answers it, and the CLI set has it; anything else
//! keeps its classification, so an existing left answer is never replaced. The left skips do not gate the fill.
use std::collections::BTreeMap;

use crate::answer_key::AnswerKey;
use crate::answer_set::AnswerSet;

pub fn cli_reference(
    left: &mut AnswerSet,
    _left_skips: &BTreeMap<AnswerKey, String>,
    right: &AnswerSet,
    cli: &AnswerSet,
) -> Vec<AnswerKey> {
    let mut added = Vec::new();
    for key in right.keys() {
        if left.contains_key(key) {
            continue;
        }
        if let Some(text) = cli.get(key) {
            left.insert(key.clone(), text.clone());
            added.push(key.clone());
        }
    }
    added
}
