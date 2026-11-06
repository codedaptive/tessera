//! The JSON reader the Liquid extractor needs: Shopify theme JSON as the fork's npm `jsonc-parser` reads it
//! (comments and trailing commas, any error dropping the file) and `{% schema %}` blocks as `JSON.parse` reads them,
//! on UTF-16 units so offsets are the fork's; and JavaScript's reading of the values it gives.

mod js_truthy;
mod js_value_string;
mod json_kind;
mod json_token;
mod json_value;
mod next_json_token;
mod parse_json;
mod scan_json_string;

pub(crate) use js_truthy::js_truthy;
pub(crate) use js_value_string::js_value_string;
pub(crate) use json_kind::JsonKind;
pub(crate) use json_token::JsonToken;
pub(crate) use json_value::JsonValue;
pub(crate) use next_json_token::next_json_token;
pub(crate) use parse_json::parse_json;
pub(crate) use scan_json_string::scan_json_string;

#[cfg(test)]
mod js_truthy_tests;
#[cfg(test)]
mod js_value_string_tests;
#[cfg(test)]
mod json_kind_tests;
#[cfg(test)]
mod json_token_tests;
#[cfg(test)]
mod json_value_tests;
#[cfg(test)]
mod next_json_token_tests;
#[cfg(test)]
mod parse_json_tests;
#[cfg(test)]
mod scan_json_string_tests;
