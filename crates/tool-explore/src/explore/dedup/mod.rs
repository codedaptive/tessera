//! Prove-it range dedup: absent or mismatched fingerprints always re-serve.

mod range_dedup;
pub use range_dedup::RangeDedup;
mod merge_ranges;
pub use merge_ranges::merge_ranges;
mod intersect_range;
pub use intersect_range::intersect_range;
mod subtract_range;
pub use subtract_range::subtract_range;
mod dedupe_range;
pub use dedupe_range::dedupe_range;
mod served_ranges_for_file;
pub use served_ranges_for_file::served_ranges_for_file;
pub mod file_fingerprint;
pub use file_fingerprint::file_fingerprint;
mod explore_dedup_enabled;
pub use explore_dedup_enabled::explore_dedup_enabled;
mod with_explore_dedup;
pub use with_explore_dedup::with_explore_dedup;
mod explore_dedup_requested;
pub(crate) use explore_dedup_requested::explore_dedup_requested;
mod format_spans;
pub use format_spans::format_spans;
mod format_back_reference;
pub use format_back_reference::format_back_reference;
mod symbols_in_spans;
pub use symbols_in_spans::symbols_in_spans;
#[cfg(test)]
mod dedupe_range_tests;
#[cfg(test)]
mod explore_dedup_enabled_tests;
#[cfg(test)]
mod explore_dedup_requested_tests;
#[cfg(test)]
mod file_fingerprint_tests;
#[cfg(test)]
mod format_back_reference_tests;
#[cfg(test)]
mod format_spans_tests;
#[cfg(test)]
mod intersect_range_tests;
#[cfg(test)]
mod merge_ranges_tests;
#[cfg(test)]
mod served_ranges_for_file_tests;
#[cfg(test)]
mod subtract_range_tests;
#[cfg(test)]
mod symbols_in_spans_tests;
#[cfg(test)]
mod with_explore_dedup_tests;
