//! Whether a JS/TS function's code binds a name before a line, or in a scope that holds at a reference (4fdda779
//! name-matcher.ts:13719-14070).

mod chain_ends;
mod closes_list;
mod group_end;
mod group_ends;
mod js_binding_encloses_reference;
mod js_block_end;
mod js_body_end;
mod js_code_binds_name;
mod js_declares_name;
mod js_for_statement_open_at_end;
mod js_function_code_through;
mod js_name_sites;
mod js_name_sites_type;
mod js_parameter_list_matches;
mod js_parameter_list_names;
mod list_match_end;
mod list_rest_ends;
mod list_scan;
mod param_part;
mod stripped_function;
mod stripped_function_type;

pub(crate) use js_binding_encloses_reference::js_binding_encloses_reference;
pub use js_code_binds_name::js_code_binds_name;

#[cfg(test)]
mod chain_ends_tests;
#[cfg(test)]
mod closes_list_tests;
#[cfg(test)]
mod group_end_tests;
#[cfg(test)]
mod group_ends_tests;
#[cfg(test)]
mod js_code_binds_name_tests;
#[cfg(test)]
mod js_declares_name_tests;
#[cfg(test)]
mod js_function_code_through_tests;
#[cfg(test)]
mod js_name_sites_tests;
#[cfg(test)]
mod js_parameter_list_names_tests;
#[cfg(test)]
mod list_rest_ends_tests;
#[cfg(test)]
mod param_part_tests;
#[cfg(test)]
mod js_binding_encloses_reference_tests;
#[cfg(test)]
mod js_block_end_tests;
#[cfg(test)]
mod js_body_end_tests;
#[cfg(test)]
mod js_for_statement_open_at_end_tests;
#[cfg(test)]
mod js_parameter_list_matches_tests;
#[cfg(test)]
mod list_match_end_tests;
#[cfg(test)]
mod list_scan_tests;
#[cfg(test)]
mod stripped_function_tests;
