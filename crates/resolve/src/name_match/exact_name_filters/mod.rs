//! The per-language candidate filters of exact-name matching (fork `name-matcher.ts:14501-14687`).

mod exact_name_filter;
mod is_bare_php_call;
mod is_bare_r_call;
mod is_define_constant;
mod is_js_family;
mod is_receiver_less_at;
mod is_receiver_less_call;
mod opens_call;
mod ref_line;
pub(crate) use exact_name_filter::exact_name_filter;
pub(crate) use is_define_constant::is_define_constant;
pub(crate) use is_js_family::is_js_family;
pub(crate) use is_receiver_less_at::is_receiver_less_at;
#[cfg(test)]
mod exact_name_filter_tests;
#[cfg(test)]
mod is_bare_php_call_tests;
#[cfg(test)]
mod is_bare_r_call_tests;
#[cfg(test)]
mod is_define_constant_tests;
#[cfg(test)]
mod is_js_family_tests;
#[cfg(test)]
mod is_receiver_less_at_tests;
#[cfg(test)]
mod is_receiver_less_call_tests;
#[cfg(test)]
mod opens_call_tests;
#[cfg(test)]
mod ref_line_tests;
