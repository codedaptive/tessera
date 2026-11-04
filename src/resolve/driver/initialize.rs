//! Refresh framework detection from the current graph and files.

use super::ReferenceResolver;

impl ReferenceResolver<'_> {
    /// Clear owned caches before detection; forget the per-language selections from the previous detection.
    pub fn initialize(&mut self) {
        self.clear_caches();
        self.detected_frameworks = self.frameworks.detect(self.ctx);
        self.frameworks_by_language.get_mut().clear();
    }
}
