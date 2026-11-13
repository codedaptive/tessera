//! Fill the reference's CLI-only gaps from the fork's CLI goldens, so rows the fork serves only through its CLI are
//! still compared with Tessera's answers.
//!
//! The left set (the fork's MCP goldens) skips rows that have no MCP form and lists them in its skipped.tsv. A row
//! qualifies only when the left set skips it and lacks an answer, the right set answers it, and the CLI set has it;
//! anything else keeps its classification, so an existing left answer is never replaced.
use std::collections::BTreeMap;

use crate::answer_key::AnswerKey;
use crate::answer_set::AnswerSet;

pub fn cli_reference(
    left: &mut AnswerSet,
    left_skips: &BTreeMap<AnswerKey, String>,
    right: &AnswerSet,
    cli: &AnswerSet,
) -> Vec<AnswerKey> {
    let mut added = Vec::new();
    for key in left_skips.keys() {
        if left.contains_key(key) || !right.contains_key(key) {
            continue;
        }
        if let Some(text) = cli.get(key) {
            left.insert(key.clone(), text.clone());
            added.push(key.clone());
        }
    }
    added
}
