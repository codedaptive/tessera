//! `FileSeeds`: the seeds one changed file holds.

use tool_support::queries_shared::BlastNode;

/// The symbols that own a changed file's code lines, in the order first found, and whether the file node is a
/// seed too (the fork's `{ symbols, file }`, blast.ts:194).
#[derive(Debug, Default)]
pub(crate) struct FileSeeds {
    pub(crate) symbols: Vec<BlastNode>,
    pub(crate) file: bool,
}
