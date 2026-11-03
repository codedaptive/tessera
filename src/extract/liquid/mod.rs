//! The Liquid extractor: the fork's `LiquidExtractor`, a hand-written scan of Liquid templates (Shopify, Jekyll) for
//! the snippets and sections they render, their schema blocks and their variables, and of Shopify JSON templates for
//! the sections they list (read by `json/`). Offsets are the fork's UTF-16 units, scanned through `js_view`.
//! Crate-internal: `extract_markup_file` is the caller.

mod add_liquid_node;
mod add_schemas;
mod add_shopify_sections;
mod add_tag_reference;
mod add_variable;
mod capture_name_ends;
mod extract_liquid;
mod find_tag_occurrences;
mod group_text;
pub(in crate::extract) mod json;
mod liquid_block_tags;
mod liquid_out;
mod liquid_position;
mod liquid_tags;
mod schema_name;
mod silent_region_at;
mod silent_regions;
mod tag_occurrence;

pub(crate) use add_liquid_node::add_liquid_node;
pub(crate) use add_schemas::add_schemas;
pub(crate) use add_shopify_sections::add_shopify_sections;
pub(crate) use add_tag_reference::add_tag_reference;
pub(crate) use add_variable::add_variable;
pub(crate) use capture_name_ends::capture_name_ends;
pub(crate) use extract_liquid::extract_liquid;
pub(crate) use find_tag_occurrences::find_tag_occurrences;
pub(crate) use group_text::group_text;
pub(crate) use liquid_block_tags::liquid_block_tags;
pub(crate) use liquid_out::LiquidOut;
pub(crate) use liquid_position::liquid_position;
pub(crate) use liquid_tags::LIQUID_TAGS;
pub(crate) use schema_name::schema_name;
pub(crate) use silent_region_at::silent_region_at;
pub(crate) use silent_regions::silent_regions;
pub(crate) use tag_occurrence::TagOccurrence;

#[cfg(test)]
mod add_liquid_node_tests;
#[cfg(test)]
mod add_schemas_tests;
#[cfg(test)]
mod add_shopify_sections_tests;
#[cfg(test)]
mod add_tag_reference_tests;
#[cfg(test)]
mod add_variable_tests;
#[cfg(test)]
mod capture_name_ends_tests;
#[cfg(test)]
mod extract_liquid_tests;
#[cfg(test)]
mod find_tag_occurrences_tests;
#[cfg(test)]
mod group_text_tests;
#[cfg(test)]
mod liquid_block_tags_tests;
#[cfg(test)]
mod liquid_out_tests;
#[cfg(test)]
mod liquid_position_tests;
#[cfg(test)]
mod liquid_tags_tests;
#[cfg(test)]
mod schema_name_tests;
#[cfg(test)]
mod silent_region_at_tests;
#[cfg(test)]
mod silent_regions_tests;
#[cfg(test)]
mod tag_occurrence_tests;
