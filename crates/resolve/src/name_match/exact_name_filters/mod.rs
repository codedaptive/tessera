//! The per-language candidate filters of exact-name matching (fork `name-matcher.ts:14501-14687`).

mod exact_name_filter;
mod fits_bare_python_call;
mod is_bare_php_call;
mod is_bare_python_call;
mod is_bare_r_call;
mod is_decorated_fixture;
mod is_define_constant;
mod is_fixture_in_reach;
mod is_js_family;
mod is_pytest_fixture;
mod is_python_locally_bound;
mod is_python_name_imported_from_outside;
mod is_python_project_module;
mod is_receiver_less_at;
mod is_receiver_less_call;
mod opens_call;
mod plugged_fixture_modules;
mod python_bound_below;
mod python_exact_name_filter;
mod python_file_bound_below;
mod python_from_imports;
mod python_memo;
mod python_memo_clear;
mod python_memo_from_imports;
mod python_statement_starts;
mod ref_line;
pub(crate) use exact_name_filter::exact_name_filter;
pub(crate) use fits_bare_python_call::fits_bare_python_call;
pub(crate) use is_bare_python_call::is_bare_python_call;
pub(crate) use is_decorated_fixture::is_decorated_fixture;
pub(crate) use is_define_constant::is_define_constant;
pub(crate) use is_fixture_in_reach::is_fixture_in_reach;
pub(crate) use is_js_family::is_js_family;
pub(crate) use is_pytest_fixture::is_pytest_fixture;
pub(crate) use is_python_locally_bound::is_python_locally_bound;
pub(crate) use is_python_name_imported_from_outside::is_python_name_imported_from_outside;
pub(crate) use is_python_project_module::is_python_project_module;
pub(crate) use is_receiver_less_at::is_receiver_less_at;
pub(crate) use plugged_fixture_modules::plugged_fixture_modules;
pub(crate) use python_bound_below::python_bound_below;
pub(crate) use python_exact_name_filter::python_exact_name_filter;
pub(crate) use python_file_bound_below::python_file_bound_below;
pub(crate) use python_from_imports::python_from_imports;
pub(crate) use python_memo::PythonMemo;
pub(crate) use python_memo_from_imports::python_memo_from_imports;
pub(crate) use python_statement_starts::python_statement_starts;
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
#[cfg(test)]
mod fits_bare_python_call_tests;
#[cfg(test)]
mod is_bare_python_call_tests;
#[cfg(test)]
mod is_decorated_fixture_tests;
#[cfg(test)]
mod is_fixture_in_reach_tests;
#[cfg(test)]
mod is_pytest_fixture_tests;
#[cfg(test)]
mod is_python_locally_bound_tests;
#[cfg(test)]
mod is_python_name_imported_from_outside_tests;
#[cfg(test)]
mod plugged_fixture_modules_tests;
#[cfg(test)]
mod python_bound_below_tests;
#[cfg(test)]
mod python_from_imports_tests;
#[cfg(test)]
mod python_statement_starts_tests;
#[cfg(test)]
mod is_python_project_module_tests;
#[cfg(test)]
mod python_exact_name_filter_tests;
#[cfg(test)]
mod python_file_bound_below_tests;
#[cfg(test)]
mod python_memo_clear_tests;
#[cfg(test)]
mod python_memo_from_imports_tests;
