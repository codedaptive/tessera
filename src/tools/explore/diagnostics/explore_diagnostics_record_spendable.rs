//! Reservation plus inherited slack available to a file.
use super::ExploreDiagnostics;
impl ExploreDiagnostics {
    pub fn record_spendable(&mut self, path: &str, chars: usize) {
        if let Some(f) = self.files.iter_mut().find(|f| f.path == path) {
            f.spendable = Some(chars);
        }
    }
}
