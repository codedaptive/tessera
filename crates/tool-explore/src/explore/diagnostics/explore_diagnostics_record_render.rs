//! Observe the source placed in the provisional response.
use super::ExploreDiagnostics;
impl ExploreDiagnostics {
    pub fn record_render(&mut self, path: &str, render: &str, source_chars: usize, clipped: bool) {
        if let Some(f) = self.files.iter_mut().find(|f| f.path == path) {
            f.render = Some(render.into());
            f.emitted_chars = source_chars;
            f.clipped = clipped;
            f.skipped = None;
        }
    }
}
