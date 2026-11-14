//! Whether a JS/TS function's code binds a name before a line (4fdda779 name-matcher.ts:13719-14070).

mod chain_ends;
mod closes_list;
mod group_end;
mod is_js_space;
mod js_code_binds_name;
mod js_declares_name;
mod js_function_code_through;
mod js_name_sites;
mod js_name_sites_type;
mod js_parameter_list_names;
mod list_rest_ends;
mod param_part;
mod skip_js_space;

pub(crate) use is_js_space::is_js_space;
pub use js_code_binds_name::js_code_binds_name;
pub(crate) use skip_js_space::skip_js_space;

#[cfg(test)]
mod chain_ends_tests;
#[cfg(test)]
mod closes_list_tests;
#[cfg(test)]
mod group_end_tests;
#[cfg(test)]
mod is_js_space_tests;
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
mod skip_js_space_tests;
