//! Impact's entry mark (SPEC-codegraph-server rule 49), one literal for both places that take it
//! off: the scorecard's strip_marks and the compare's output_text_strips. A constant has no
//! behaviour, so it has no sibling test; the two strips' tests prove it.

/// The mark impact's text answer puts after an entry reached only through uncertain edges.
pub const UNCERTAIN_MARK: &str = "[reached only through uncertain edges]";
