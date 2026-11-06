//! Record the first selection gate.
use super::ExploreDiagnostics;
impl ExploreDiagnostics {
    pub fn set_low_value_filtered(&mut self, grouped: usize, kept: usize) {
        self.stages = [grouped, kept, kept, kept];
    }
}
