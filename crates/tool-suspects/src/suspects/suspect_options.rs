//! `SuspectOptions`: how many targets, and edges per target, the ranking keeps (fork `SuspectOptions`).

/// Caps on the ranking. The fork's `isStdMethod` option is `SuspectFacts::is_std_method` here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SuspectOptions {
    /// Most targets returned; `None` returns every target.
    pub limit: Option<usize>,
    /// Most edges listed per target; `Suspect::edge_count` still counts all of them.
    pub max_edges_per_target: usize,
}
