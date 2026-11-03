//! Observe withheld spans; zero clears savings after an anti-abandonment restore.
use super::ExploreDiagnostics;
use crate::tools::explore::session::ExploreLineRange;
impl ExploreDiagnostics {
    pub fn record_dedup(&mut self, path: &str, saved_chars: usize, covered: &[ExploreLineRange]) {
        if let Some(f) = self.files.iter_mut().find(|f| f.path == path) {
            f.dedup_saved_chars = saved_chars;
            f.dedup_covered = covered.iter().map(|r| [r.start, r.end]).collect();
        }
    }
}
