//! Decoding the kernel's five flat tables (meta, nodes, edges, refs, arena; layout in `kernel/src/buffers.rs`) into
//! the shared data model, field for field as the fork's `decodeExtractBuffers` (`src/extraction/kernel/decode.ts`)
//! does. Crate-internal: `extract_file` is the only caller.

mod arena_list;
mod arena_str;
mod decode_edge;
mod decode_meta;
mod decode_node;
mod decode_ref;
mod decode_tables;
mod endpoint_id;
mod merge_extra_json;
mod read_u32;
mod table_meta;
mod tri_flag;

pub(crate) use decode_tables::decode_tables;

#[cfg(test)]
mod arena_list_tests;
#[cfg(test)]
mod arena_str_tests;
#[cfg(test)]
mod decode_edge_tests;
#[cfg(test)]
mod decode_meta_tests;
#[cfg(test)]
mod decode_node_tests;
#[cfg(test)]
mod decode_ref_tests;
#[cfg(test)]
mod decode_tables_tests;
#[cfg(test)]
mod endpoint_id_tests;
#[cfg(test)]
mod merge_extra_json_tests;
#[cfg(test)]
mod read_u32_tests;
#[cfg(test)]
mod table_meta_tests;
#[cfg(test)]
mod test_tables;
#[cfg(test)]
mod tri_flag_tests;
