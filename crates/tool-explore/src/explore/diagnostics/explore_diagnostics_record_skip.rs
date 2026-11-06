//! First skip reason wins; a blanket cap sweep cannot obscure a specific failure.
use super::ExploreDiagnostics;
impl ExploreDiagnostics {
    pub fn record_skip(&mut self, path: &str, reason: &str) {
        if let Some(f) = self
            .files
            .iter_mut()
            .find(|f| f.path == path && f.render.is_none() && f.skipped.is_none())
        {
            f.skipped = Some(reason.into());
        }
    }
}
