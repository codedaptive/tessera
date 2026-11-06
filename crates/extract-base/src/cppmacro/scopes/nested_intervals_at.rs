//! `NestedIntervals::at`: the fork's `at`.

use super::NestedIntervals;

impl<T: Clone> NestedIntervals<T> {
    /// The values of the intervals holding `offset` (open < offset < close), outermost first.
    pub(crate) fn at(&self, offset: usize) -> Vec<T> {
        let mut out = Vec::new();
        let mut k = self.innermost(offset);
        while let Some(i) = k {
            out.push(self.values[i].clone());
            k = self.parents[i];
        }
        out.reverse();
        out
    }
}
