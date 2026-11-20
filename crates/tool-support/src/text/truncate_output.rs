//! `truncate_output`: the fork's cap on a tool answer's length.

use super::truncate_output_leaving::truncate_output_leaving;

/// The fork's `truncateOutput`: `truncate_output_leaving` with no room reserved, so the cap is the full
/// `MAX_OUTPUT_LENGTH` of 15,000 UTF-16 units.
pub fn truncate_output(text: &str) -> String {
    truncate_output_leaving(text, 0)
}
