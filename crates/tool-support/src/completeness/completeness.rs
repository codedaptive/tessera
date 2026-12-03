//! `Completeness`: the reasons one answer may be missing edges.

use super::CompletenessReason;

/// The reasons that apply to one answer, in the order they were added; empty means the answer is complete
/// (SPEC-codegraph-server rule 45). `completeness_line` and `completeness_json` print them in rule 46's order.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Completeness {
    pub reasons: Vec<CompletenessReason>,
}
