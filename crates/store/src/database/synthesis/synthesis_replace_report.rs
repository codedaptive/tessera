//! `SynthesisReplaceReport`: what one `Store::replace_synthesized_edges` removed and wrote.

/// The counts of one synthesis replace.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SynthesisReplaceReport {
    /// Synthesized edges deleted: the whole earlier set.
    pub removed_edges: usize,
    /// New edges stored.
    pub inserted_edges: usize,
    /// New edges not stored because the same edge (source, target, kind, line, column) already was.
    pub duplicate_edges: usize,
    /// `synthesis_inputs` rows written: the distinct input files the index holds as files.
    pub inputs: usize,
}
