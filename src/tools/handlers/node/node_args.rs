//! `NodeArgs`: the arguments of one `codegraph_node` call.

/// The call's arguments as the fork's `handleNode` reads them (`read_node_args`).
#[derive(Debug, Clone, PartialEq)]
pub struct NodeArgs {
    /// `symbol`, trimmed; empty when absent or not a string.
    pub symbol: String,
    /// `file`, trimmed; `None` when absent, empty or not a string.
    pub file: Option<String>,
    /// `line`, when it is a number above 0.
    pub line: Option<f64>,
    /// `offset`, when it is a number above 0, cut to a whole number.
    pub offset: Option<usize>,
    /// `limit`, when it is a number above 0, cut to a whole number.
    pub limit: Option<usize>,
    /// `includeCode`: true only when the call says `true`.
    pub include_code: bool,
    /// `symbolsOnly`: true only when the call says `true`.
    pub symbols_only: bool,
}
