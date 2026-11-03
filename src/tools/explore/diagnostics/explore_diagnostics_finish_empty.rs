//! An empty gather still produces a diagnostic record.
use super::ExploreDiagnostics;
impl ExploreDiagnostics {
    pub fn finish_empty(&mut self, reason: &str) {
        self.note = Some(reason.into());
        self.emit(&self.build_report("", 0, 0, 0));
    }
}
