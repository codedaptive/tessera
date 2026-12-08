//! `XiuCliArgs`: a parsed Xiu command line.
//!
//! Data only, with no behaviour of its own, so owed no unit test.

/// The operands as typed, in order, and the options; `None` or `false` when absent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct XiuCliArgs {
    pub operands: Vec<String>,
    /// `-p|--path`: where the index is looked for, resolved against the working directory.
    pub path: Option<String>,
    pub json: bool,
}
