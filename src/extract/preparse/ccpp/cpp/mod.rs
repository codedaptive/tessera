//! C++'s passes (the C++-only blanks and rewrites of the fork's `languages/c-cpp.ts`) and its pipeline,
//! `pre_parse_cpp`.

mod blank_cpp_api_prefix_macros;
mod blank_cpp_declarator_attribute_macros;
mod blank_cpp_export_macros;
mod blank_cpp_inline_annotation_macros;
mod blank_cpp_inline_macros;
mod blank_cpp_leading_attribute_macros;
mod blank_cpp_pointer_annotation_macros;
mod blank_cpp_trailing_attribute_macros;
mod blank_metal_attributes;
mod closes_parameter_list;
mod cpp_angle_args_end;
mod flatten_mid_statement_conditionals;
mod follows_declared_name;
mod is_cpp_keyword;
mod is_cpp_paren_keyword;
mod is_cpp_type_keyword;
mod leading_declaration_follows;
mod leaves_statement_open;
mod normalize_cpp_com_interfaces;
mod pre_parse_cpp;
mod rewrite_cpp_access_macros;
mod skip_cpp_angle_args;

pub(crate) use blank_cpp_api_prefix_macros::blank_cpp_api_prefix_macros;
pub(crate) use blank_cpp_declarator_attribute_macros::blank_cpp_declarator_attribute_macros;
pub(crate) use blank_cpp_export_macros::blank_cpp_export_macros;
pub(crate) use blank_cpp_inline_annotation_macros::blank_cpp_inline_annotation_macros;
pub(crate) use blank_cpp_inline_macros::blank_cpp_inline_macros;
pub(crate) use blank_cpp_leading_attribute_macros::blank_cpp_leading_attribute_macros;
pub(crate) use blank_cpp_pointer_annotation_macros::blank_cpp_pointer_annotation_macros;
pub(crate) use blank_cpp_trailing_attribute_macros::blank_cpp_trailing_attribute_macros;
pub(crate) use blank_metal_attributes::blank_metal_attributes;
pub(crate) use closes_parameter_list::closes_parameter_list;
pub(crate) use cpp_angle_args_end::cpp_angle_args_end;
pub(crate) use flatten_mid_statement_conditionals::flatten_mid_statement_conditionals;
pub(crate) use follows_declared_name::follows_declared_name;
pub(crate) use is_cpp_keyword::is_cpp_keyword;
pub(crate) use is_cpp_paren_keyword::is_cpp_paren_keyword;
pub(crate) use is_cpp_type_keyword::is_cpp_type_keyword;
pub(crate) use leading_declaration_follows::leading_declaration_follows;
pub(crate) use leaves_statement_open::leaves_statement_open;
pub(crate) use normalize_cpp_com_interfaces::normalize_cpp_com_interfaces;
pub(crate) use pre_parse_cpp::pre_parse_cpp;
pub(crate) use rewrite_cpp_access_macros::rewrite_cpp_access_macros;
pub(crate) use skip_cpp_angle_args::skip_cpp_angle_args;

#[cfg(test)]
mod blank_cpp_api_prefix_macros_tests;
#[cfg(test)]
mod blank_cpp_declarator_attribute_macros_tests;
#[cfg(test)]
mod blank_cpp_export_macros_tests;
#[cfg(test)]
mod blank_cpp_inline_annotation_macros_tests;
#[cfg(test)]
mod blank_cpp_inline_macros_tests;
#[cfg(test)]
mod blank_cpp_leading_attribute_macros_tests;
#[cfg(test)]
mod blank_cpp_pointer_annotation_macros_tests;
#[cfg(test)]
mod blank_cpp_trailing_attribute_macros_tests;
#[cfg(test)]
mod blank_metal_attributes_tests;
#[cfg(test)]
mod closes_parameter_list_tests;
#[cfg(test)]
mod cpp_angle_args_end_tests;
#[cfg(test)]
mod flatten_mid_statement_conditionals_tests;
#[cfg(test)]
mod follows_declared_name_tests;
#[cfg(test)]
mod is_cpp_keyword_tests;
#[cfg(test)]
mod is_cpp_paren_keyword_tests;
#[cfg(test)]
mod is_cpp_type_keyword_tests;
#[cfg(test)]
mod leading_declaration_follows_tests;
#[cfg(test)]
mod leaves_statement_open_tests;
#[cfg(test)]
mod normalize_cpp_com_interfaces_tests;
#[cfg(test)]
mod pre_parse_cpp_tests;
#[cfg(test)]
mod rewrite_cpp_access_macros_tests;
#[cfg(test)]
mod skip_cpp_angle_args_tests;
