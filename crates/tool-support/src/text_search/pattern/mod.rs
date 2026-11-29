//! The JS pattern check: grep-core.ts's `new RegExp` check of a pattern, before the regex search runs it.

mod js_pattern_error;
mod regexp_atom_escape;
mod regexp_capture_name;
mod regexp_character_class;
mod regexp_character_escape;
mod regexp_close_group;
mod regexp_current;
mod regexp_group;
mod regexp_hex_escape;
mod regexp_identifier;
mod regexp_interval_quantifier;
mod regexp_open_group;
mod regexp_parse;
mod regexp_parser;
mod regexp_quantifier;
mod regexp_scan_captures;
mod regexp_unicode_escape;
pub(crate) use js_pattern_error::js_pattern_error;
#[cfg(test)]
mod js_pattern_error_tests;
#[cfg(test)]
mod regexp_atom_escape_tests;
#[cfg(test)]
mod regexp_capture_name_tests;
#[cfg(test)]
mod regexp_character_class_tests;
#[cfg(test)]
mod regexp_character_escape_tests;
#[cfg(test)]
mod regexp_close_group_tests;
#[cfg(test)]
mod regexp_current_tests;
#[cfg(test)]
mod regexp_hex_escape_tests;
#[cfg(test)]
mod regexp_identifier_tests;
#[cfg(test)]
mod regexp_interval_quantifier_tests;
#[cfg(test)]
mod regexp_open_group_tests;
#[cfg(test)]
mod regexp_parse_tests;
#[cfg(test)]
mod regexp_quantifier_tests;
#[cfg(test)]
mod regexp_scan_captures_tests;
#[cfg(test)]
mod regexp_unicode_escape_tests;
