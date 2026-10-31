//! The single-file-component extractors: the fork's Svelte, Vue and Astro extractors and the Razor/Blazor one,
//! hand-written scans of the component markup that hand each script block to the kernel (`extract_file`) and fold
//! its result into the component (the fork's `sfc-script.ts`). Offsets are the fork's UTF-16 units, scanned
//! through `js_view`. Crate-internal: `extract_markup_file` is the caller.

mod astro;
mod component_name;
mod component_node;
mod contains_edge;
mod covered_lines;
mod expression_calls;
mod extract_script_block;
mod fold_script_result;
mod markup_node;
mod markup_ref;
mod now_ms;
mod pascal_tag_refs;
mod razor;
mod script_block;
mod script_blocks;
mod script_fold;
mod sfc_file_node;
mod sfc_script_language;
mod sfc_skeleton;
mod svelte;
mod vue;

pub(crate) use astro::extract_astro;
pub(crate) use component_name::component_name;
pub(crate) use component_node::component_node;
pub(crate) use contains_edge::contains_edge;
pub(crate) use covered_lines::covered_lines;
pub(crate) use expression_calls::expression_calls;
pub(crate) use extract_script_block::extract_script_block;
pub(crate) use fold_script_result::fold_script_result;
pub(crate) use markup_node::markup_node;
pub(crate) use markup_ref::markup_ref;
pub(crate) use now_ms::now_ms;
pub(crate) use pascal_tag_refs::pascal_tag_refs;
pub(crate) use razor::extract_razor;
pub(crate) use script_block::ScriptBlock;
pub(crate) use script_blocks::script_blocks;
pub(crate) use script_fold::ScriptFold;
pub(crate) use sfc_file_node::sfc_file_node;
pub(crate) use sfc_script_language::sfc_script_language;
pub(crate) use sfc_skeleton::sfc_skeleton;
pub(crate) use svelte::extract_svelte;
pub(crate) use vue::extract_vue;

#[cfg(test)]
mod component_name_tests;
#[cfg(test)]
mod component_node_tests;
#[cfg(test)]
mod contains_edge_tests;
#[cfg(test)]
mod covered_lines_tests;
#[cfg(test)]
mod expression_calls_tests;
#[cfg(test)]
mod extract_script_block_tests;
#[cfg(test)]
mod fold_script_result_tests;
#[cfg(test)]
mod markup_node_tests;
#[cfg(test)]
mod markup_ref_tests;
#[cfg(test)]
mod now_ms_tests;
#[cfg(test)]
mod pascal_tag_refs_tests;
#[cfg(test)]
mod script_block_tests;
#[cfg(test)]
mod script_blocks_tests;
#[cfg(test)]
mod script_fold_tests;
#[cfg(test)]
mod sfc_file_node_tests;
#[cfg(test)]
mod sfc_script_language_tests;
#[cfg(test)]
mod sfc_skeleton_tests;
