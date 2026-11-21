//! Reference resolution drivers, name matching, language-specific strategies and callback-edge synthesis.

mod cached_bytes_regex;
pub(crate) mod cpp;
pub mod driver;
pub mod frameworks;
pub(crate) mod import_scope;
mod is_js_space;
mod is_plain_identifier;
pub(crate) mod js;
pub mod name_match;
pub mod objc;
pub(crate) mod python;
pub(crate) mod vbnet;
pub mod rust;
pub mod store_driver;
pub mod swift;
pub mod synthesis;
mod type_member_kinds;

use ::resolve_base::cached_regex;

#[cfg(test)]
mod cached_bytes_regex_tests;
#[cfg(test)]
mod is_js_space_tests;
#[cfg(test)]
mod is_plain_identifier_tests;
#[cfg(test)]
mod test_support;
