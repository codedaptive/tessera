//! `NestedIntervals`: the fork's class of that name in `cpp-brace-scopes.ts`.

/// Intervals that nest properly, added in order of their opening offset, each holding a value. Interval `k` is
/// `(opens[k], closes[k])` with `values[k]`, inside interval `parents[k]` (None at the top). `NestedIntervals::add`
/// keeps the four in step.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct NestedIntervals<T> {
    /// Each interval's opening offset, ascending.
    pub(crate) opens: Vec<usize>,
    /// Each interval's closing offset.
    pub(crate) closes: Vec<usize>,
    /// The interval each one lies in.
    pub(crate) parents: Vec<Option<usize>>,
    /// Each interval's value.
    pub(crate) values: Vec<T>,
}
