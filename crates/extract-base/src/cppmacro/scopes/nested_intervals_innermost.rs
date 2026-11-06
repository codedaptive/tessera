//! `NestedIntervals::innermost`: the fork's private `innermost`.

use super::NestedIntervals;

impl<T> NestedIntervals<T> {
    /// The innermost interval holding `offset` (open < offset < close): the last one opening before it, or one of
    /// those around that one; None when no interval holds it.
    pub(crate) fn innermost(&self, offset: usize) -> Option<usize> {
        let mut k = self.opens.partition_point(|&o| o < offset).checked_sub(1);
        while let Some(i) = k {
            if self.closes[i] > offset {
                break;
            }
            k = self.parents[i];
        }
        k
    }
}
