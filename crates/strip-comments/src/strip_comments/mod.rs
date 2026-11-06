//! Blanking comments and string contents so a regex over source text cannot match inside them (fork
//! `src/resolution/strip-comments.ts`). Every function returns text of the same byte length, newlines kept, so a
//! match offset in the result is the same offset in the source. Shared by the language resolvers, name matching and
//! the framework scanners.

mod blank_range;
pub mod blank_string_contents;
mod byte_at;
mod comment_lang;
mod into_text;
mod is_regex_start_before;
mod skip_block;
mod skip_line;
mod skip_quoted;
mod strip_c_style;
pub mod strip_comments_for_regex;
mod strip_erlang;
mod strip_go;
mod strip_php;
mod strip_python;
mod strip_ruby;
mod strip_rust;
pub use blank_string_contents::blank_string_contents;
pub use comment_lang::CommentLang;
pub use is_regex_start_before::is_regex_start_before;
pub use strip_comments_for_regex::strip_comments_for_regex;
#[cfg(test)]
mod blank_range_tests;
#[cfg(test)]
mod blank_string_contents_tests;
#[cfg(test)]
mod byte_at_tests;
#[cfg(test)]
mod into_text_tests;
#[cfg(test)]
mod is_regex_start_before_tests;
#[cfg(test)]
mod skip_block_tests;
#[cfg(test)]
mod skip_line_tests;
#[cfg(test)]
mod skip_quoted_tests;
#[cfg(test)]
mod strip_c_style_tests;
#[cfg(test)]
mod strip_comments_for_regex_tests;
#[cfg(test)]
mod strip_erlang_tests;
#[cfg(test)]
mod strip_fork_wrong_tests;
#[cfg(test)]
mod strip_go_tests;
#[cfg(test)]
mod strip_php_tests;
#[cfg(test)]
mod strip_python_tests;
#[cfg(test)]
mod strip_ruby_tests;
#[cfg(test)]
mod strip_rust_tests;
