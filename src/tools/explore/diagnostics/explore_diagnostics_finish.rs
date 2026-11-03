//! Emit one final diagnostic, with attribution from the delivered text.
use super::ExploreDiagnostics;
impl ExploreDiagnostics {
    pub fn finish(
        &mut self,
        text: &str,
        allocated_chars: usize,
        hard_ceiling: usize,
        files_included: usize,
    ) {
        self.emit(&self.build_report(text, allocated_chars, hard_ceiling, files_included));
    }
}
