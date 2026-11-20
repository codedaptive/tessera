//! `compute_path_proximity`: directory proximity between two file paths.

use super::dir_segments::dir_segments;
use super::path_proximity_from_dirs::path_proximity_from_dirs;

/// Directory proximity of two file paths: 15 points per shared leading directory, capped at 80.
pub(crate) fn compute_path_proximity(a: &str, b: &str) -> usize {
    path_proximity_from_dirs(&dir_segments(a), b)
}

// Staging mount until the wiring step: `name_match/mod.rs` is held for another order, so `match_by_file_path` is
// compiled for its tests from here. The wiring step moves this declaration to `mod.rs`.
#[cfg(test)]
#[path = "match_by_file_path.rs"]
mod match_by_file_path;
