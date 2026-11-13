//! `BlastFocus`: a session focus as one blast call applies it.

/// The fork's `BlastArgs.focus`: `prefixes` is the membership rule (`None` when the focus holds the whole index, so
/// nothing is outside it), `dirs` names the focus in the "Outside focus" heading.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlastFocus {
    /// The index-relative prefixes a dependent must sit under to be inside the focus.
    pub prefixes: Option<Vec<String>>,
    /// The focus directories, joined with ", ".
    pub dirs: String,
}
