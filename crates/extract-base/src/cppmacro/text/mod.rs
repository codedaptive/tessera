//! extract-base's modules from the extract lane.

pub mod block_comment_end;
pub mod is_raw_string_prefix;
pub mod line_comment_end;
pub mod raw_string_end;
pub use block_comment_end::block_comment_end;
pub use is_raw_string_prefix::is_raw_string_prefix;
pub use line_comment_end::line_comment_end;
pub use raw_string_end::raw_string_end;
#[cfg(test)]
mod block_comment_end_tests;
#[cfg(test)]
mod is_raw_string_prefix_tests;
#[cfg(test)]
mod line_comment_end_tests;
#[cfg(test)]
mod raw_string_end_tests;
