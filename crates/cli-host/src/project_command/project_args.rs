//! `ProjectArgs`: what the `project` command's arguments ask for.

/// The parsed `project` command line. `Help` and `Fail` carry the whole text to print: help on stdout with exit 0,
/// a failure on stderr with exit 1. The path of `Seed`, `Pin`, `Unpin` and `Remove` is the operand as given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ProjectArgs {
    List { json: bool },
    Seed(String),
    Pin(String),
    Unpin(String),
    Remove(String),
    Help(String),
    Fail(String),
}
