//! `filtered_page_limit`: `readFilteredPage`'s strict-equality stop (queries.ts:1934, :1943).

/// Zero is empty; a finite positive integer sets the page size, saturating at `usize::MAX`.
/// Other numbers read all rows because the fork's page-length equality cannot match them.
pub(crate) fn filtered_page_limit(value: f64) -> usize {
    if value >= 0.0 && value.is_finite() && value.fract() == 0.0 {
        value as usize
    } else {
        usize::MAX
    }
}
