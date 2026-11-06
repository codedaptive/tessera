//! extract-base's modules from the extract lane.

pub mod commonjs_require_refs;
mod strip_c_style_comments;
pub use commonjs_require_refs::commonjs_require_refs;
pub(crate) use strip_c_style_comments::strip_c_style_comments;
#[cfg(test)]
mod commonjs_require_refs_tests;
#[cfg(test)]
mod strip_c_style_comments_tests;
