//! Reading JSON with comments (tsconfig, package.json, oh-package.json5, deno.json), keeping object order.

mod ordered_json;
mod ordered_json_as_array;
mod ordered_json_as_str;
mod ordered_json_deserialize;
mod ordered_json_entries;
mod ordered_json_get;
mod ordered_json_is_object;
mod read_jsonc_file;
mod strip_jsonc;

pub use ordered_json::OrderedJson;
pub use read_jsonc_file::read_jsonc_file;
pub use strip_jsonc::strip_jsonc;

#[cfg(test)]
mod ordered_json_tests;
#[cfg(test)]
mod read_jsonc_file_tests;
#[cfg(test)]
mod strip_jsonc_tests;
