//! JavaScript string semantics for the passes ported from the fork's TypeScript: a source is its UTF-16 code units
//! (`Vec<u16>`, so every offset and length is the one JavaScript computes), scanned through `js_view`, one byte per
//! unit, with JavaScript's `\s`, `\w`, `trim` and regex reading.

mod blank_units;
mod index_of;
mod is_js_space;
mod is_line_start;
mod is_word;
mod js_number_string;
mod js_regex;
mod js_replace_all;
mod js_trim;
mod js_trim_units;
mod js_view;
mod line_number;
mod line_ranges;
mod line_starts;
mod paren_group_end;
mod quoted_paren_close;
mod strip_line_comment;
mod word_end;

pub(crate) use blank_units::blank_units;
pub(crate) use index_of::index_of;
pub(crate) use is_js_space::is_js_space;
pub(crate) use is_line_start::is_line_start;
pub(crate) use is_word::is_word;
pub(crate) use js_number_string::js_number_string;
pub(crate) use js_regex::js_regex;
pub(crate) use js_replace_all::js_replace_all;
pub(crate) use js_trim::js_trim;
pub(crate) use js_trim_units::js_trim_units;
pub(crate) use js_view::js_view;
pub(crate) use line_number::line_number;
pub(crate) use line_ranges::line_ranges;
pub(crate) use line_starts::line_starts;
pub(crate) use paren_group_end::paren_group_end;
pub(crate) use quoted_paren_close::quoted_paren_close;
pub(crate) use strip_line_comment::strip_line_comment;
pub(crate) use word_end::word_end;

#[cfg(test)]
mod blank_units_tests;
#[cfg(test)]
mod index_of_tests;
#[cfg(test)]
mod is_js_space_tests;
#[cfg(test)]
mod is_line_start_tests;
#[cfg(test)]
mod is_word_tests;
#[cfg(test)]
mod js_number_string_tests;
#[cfg(test)]
mod js_regex_tests;
#[cfg(test)]
mod js_replace_all_tests;
#[cfg(test)]
mod js_trim_tests;
#[cfg(test)]
mod js_trim_units_tests;
#[cfg(test)]
mod js_view_tests;
#[cfg(test)]
mod line_number_tests;
#[cfg(test)]
mod line_ranges_tests;
#[cfg(test)]
mod line_starts_tests;
#[cfg(test)]
mod paren_group_end_tests;
#[cfg(test)]
mod quoted_paren_close_tests;
#[cfg(test)]
mod strip_line_comment_tests;
#[cfg(test)]
mod word_end_tests;
