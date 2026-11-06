//! `shared_dir_depth`: how many leading directories two file paths share.

use super::dir_segments::dir_segments;

/// The number of leading directory segments two file paths share, uncapped.
pub(crate) fn shared_dir_depth(a: &str, b: &str) -> usize {
    dir_segments(a)
        .iter()
        .zip(dir_segments(b))
        .take_while(|(x, y)| **x == *y)
        .count()
}
