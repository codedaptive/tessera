//! Whether a JS/TS function's code binds a name before a line (4fdda779 name-matcher.ts:13719-14081).

mod is_js_space;
mod js_code_binds_name;
mod js_declares_name;
mod js_function_code_through;
mod js_name_sites;
mod js_parameter_list_names;
mod param_list_tail;
mod param_part;
mod skip_js_space;

pub(crate) use is_js_space::is_js_space;
pub use js_code_binds_name::js_code_binds_name;
pub(crate) use skip_js_space::skip_js_space;

#[cfg(test)]
mod js_code_binds_name_tests;
#[cfg(test)]
mod js_parameter_list_names_tests;
