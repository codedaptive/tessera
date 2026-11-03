//! Missing reservations are not source slots and must never be spent.
use super::ExploreAllocation;
impl ExploreAllocation {
    pub(crate) fn reserved(&self, path: &str) -> Option<usize> {
        self.allowances
            .iter()
            .find(|(p, _)| p == path)
            .map(|(_, n)| *n)
    }
}
