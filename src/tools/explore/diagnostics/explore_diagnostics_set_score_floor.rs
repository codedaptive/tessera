//! Record the relevance score floor without influencing selection.
use super::ExploreDiagnostics;
impl ExploreDiagnostics {
    pub fn set_score_floor(&mut self, floor: f64, kept: usize) {
        self.score_floor = floor;
        self.stages[2] = kept;
        self.stages[3] = kept;
    }
}
