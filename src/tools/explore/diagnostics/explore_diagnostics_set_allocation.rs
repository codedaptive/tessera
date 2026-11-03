//! Observe reservations and cliffed candidates.
use super::ExploreDiagnostics;
impl ExploreDiagnostics {
    pub fn set_allocation(
        &mut self,
        allowances: &[(String, usize)],
        cliffed: &[String],
        cliff_at: f64,
        pool: usize,
    ) {
        self.alloc_pool = pool;
        self.alloc_cliff_at = cliff_at;
        self.alloc_cliffed = cliffed.to_vec();
        for (path, chars) in allowances {
            if let Some(f) = self.files.iter_mut().find(|f| &f.path == path) {
                f.allowance = Some(*chars);
            }
        }
        for path in cliffed {
            if let Some(f) = self.files.iter_mut().find(|f| &f.path == path) {
                f.allowance = Some(0);
            }
        }
    }
}
