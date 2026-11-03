//! Ceiling after holding back the reservations owed to unreached files.
use super::ExploreDiagnostics;
impl ExploreDiagnostics {
    pub fn record_funded(&mut self, path: &str, chars: usize) {
        if let Some(f) = self.files.iter_mut().find(|f| f.path == path) {
            f.funded = Some(chars);
        }
    }
}
