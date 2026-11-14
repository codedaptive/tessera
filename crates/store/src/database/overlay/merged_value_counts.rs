//! `merged_value_counts`: per-value counts of a stack from its layers' counts.

/// `(value, rows)` for each of `values` the stack holds at least once, in the order of `values` (the order
/// `value_counts` answers in): the `base` counts, less one for each value in `removed`, plus the `overlay` counts. A
/// value not in `values` is ignored, and a count that would go below zero stops at zero.
pub(in crate::database) fn merged_value_counts<E: Copy + PartialEq>(
    values: &[E],
    base: Vec<(E, usize)>,
    removed: impl IntoIterator<Item = E>,
    overlay: Vec<(E, usize)>,
) -> Vec<(E, usize)> {
    let mut totals = vec![0usize; values.len()];
    let slot = |value: E| values.iter().position(|known| *known == value);
    for (value, count) in base {
        if let Some(at) = slot(value) {
            totals[at] += count;
        }
    }
    for value in removed {
        if let Some(at) = slot(value) {
            totals[at] = totals[at].saturating_sub(1);
        }
    }
    for (value, count) in overlay {
        if let Some(at) = slot(value) {
            totals[at] += count;
        }
    }
    values.iter().copied().zip(totals).filter(|(_, count)| *count > 0).collect()
}
