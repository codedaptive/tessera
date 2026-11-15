//! Fill the reference's CLI-only gaps from the fork's CLI goldens, so rows the fork answers only through its CLI are
//! still compared with Tessera's answers.
//!
//! A key the right set answers, the left set (the fork's MCP goldens) lacks and the CLI set has is filled when it is a
//! row the left set skips, or any row of a tool the left set neither answers nor skips (a CLI-only tool). Which tools
//! the left set answers is decided from the left set as given, before any fill. Any other missing left answer stays
//! missing, so the comparison still reports a fork MCP answer that should exist; an existing left answer is never
//! replaced.
use std::collections::{BTreeMap, BTreeSet};

use crate::answer_key::AnswerKey;
use crate::answer_set::AnswerSet;

pub fn cli_reference(
    left: &mut AnswerSet,
    left_skips: &BTreeMap<AnswerKey, String>,
    right: &AnswerSet,
    cli: &AnswerSet,
) -> Vec<AnswerKey> {
    let left_tools: BTreeSet<String> = left.keys().chain(left_skips.keys()).map(|key| key.tool.clone()).collect();
    let mut added = Vec::new();
    for key in right.keys() {
        let eligible = left_skips.contains_key(key) || !left_tools.contains(&key.tool);
        if left.contains_key(key) || !eligible {
            continue;
        }
        if let Some(text) = cli.get(key) {
            left.insert(key.clone(), text.clone());
            added.push(key.clone());
        }
    }
    added
}
