//! `NestedIntervals::add`: the fork's `add`.

use super::NestedIntervals;

impl<T> NestedIntervals<T> {
    /// Adds the interval `(open, close)` holding `value`. One that is empty, opens at or before the last one added,
    /// or crosses one that holds it, is refused (false).
    pub(crate) fn add(&mut self, open: usize, close: usize, value: T) -> bool {
        if close <= open || self.opens.last().is_some_and(|&last| open <= last) {
            return false;
        }
        let parent = self.innermost(open);
        if parent.is_some_and(|p| close >= self.closes[p]) {
            return false;
        }
        self.opens.push(open);
        self.closes.push(close);
        self.parents.push(parent);
        self.values.push(value);
        true
    }
}
