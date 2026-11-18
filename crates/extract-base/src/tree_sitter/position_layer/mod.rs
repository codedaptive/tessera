//! The position layer: parse a source in a chosen encoding and read node positions as UTF-8 bytes of that source.

mod offset_map;
mod offset_map_utf8_byte;
mod offset_map_utf8_point;
mod parse_encoding;
mod parse_source;
mod position_layer;
mod position_layer_byte_range;
mod position_layer_end_byte;
mod position_layer_end_position;
mod position_layer_start_byte;
mod position_layer_start_position;
mod position_layer_text;
mod offset_map_tree_byte;
mod position_layer_descendant_for_byte_range;
mod position_layer_identity;
mod walk_source;
mod walk_source_byte_range;
mod walk_source_descendant_for_byte_range;
mod walk_source_end_byte;
mod walk_source_end_position;
mod walk_source_node_text;
mod walk_source_start_byte;
mod walk_source_start_position;
mod walk_source_utf8;
pub use offset_map::OffsetMap;
pub use parse_encoding::ParseEncoding;
pub use parse_source::parse_source;
pub use position_layer::PositionLayer;
pub use walk_source::WalkSource;
#[cfg(test)]
mod offset_map_tests;
#[cfg(test)]
mod offset_map_utf8_byte_tests;
#[cfg(test)]
mod offset_map_utf8_point_tests;
#[cfg(test)]
mod parse_encoding_tests;
#[cfg(test)]
mod parse_source_tests;
#[cfg(test)]
mod position_layer_byte_range_tests;
#[cfg(test)]
mod position_layer_end_byte_tests;
#[cfg(test)]
mod position_layer_end_position_tests;
#[cfg(test)]
mod position_layer_start_byte_tests;
#[cfg(test)]
mod position_layer_start_position_tests;
#[cfg(test)]
mod position_layer_tests;
#[cfg(test)]
mod position_layer_text_tests;
#[cfg(test)]
mod utf16_parse_fixture;
#[cfg(test)]
mod offset_map_tree_byte_tests;
#[cfg(test)]
mod position_layer_descendant_for_byte_range_tests;
#[cfg(test)]
mod position_layer_identity_tests;
#[cfg(test)]
mod walk_source_tests;
#[cfg(test)]
mod walk_source_node_text_tests;
#[cfg(test)]
mod walk_source_byte_range_tests;
#[cfg(test)]
mod walk_source_start_byte_tests;
#[cfg(test)]
mod walk_source_end_byte_tests;
#[cfg(test)]
mod walk_source_start_position_tests;
#[cfg(test)]
mod walk_source_end_position_tests;
#[cfg(test)]
mod walk_source_descendant_for_byte_range_tests;
#[cfg(test)]
mod walk_source_utf8_tests;
