//! Record graph-gate inputs and output count.
use super::ExploreDiagnostics;
impl ExploreDiagnostics {
    pub fn set_relevance_gate(
        &mut self,
        max_graph: f64,
        threshold: f64,
        applied: bool,
        kept: usize,
    ) {
        self.max_graph = max_graph;
        self.graph_gate_threshold = threshold;
        self.graph_gate_applied = applied;
        self.stages[3] = kept;
    }
}
