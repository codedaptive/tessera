//! `unsettled_text`: the text answer of a read whose every try saw the index change.

use ::store::LayerState;

use super::{completeness_line, index_state_line, unsettled_completeness};

/// `unsettled_completeness`'s line, a newline, then the `Index:` lines of `states` (the last states seen), with no
/// closing newline (SPEC-codegraph-server rule 54).
pub fn unsettled_text(states: &[LayerState]) -> String {
    format!("{}\n{}", completeness_line(&unsettled_completeness()), index_state_line(states))
}
