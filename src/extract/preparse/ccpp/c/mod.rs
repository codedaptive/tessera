//! C's preparse passes and helpers from the fork's `languages/c-cpp.ts`, and their pipeline, `pre_parse_c`.

mod blank_c_auto_inference;
mod blank_c_cplusplus_guard_bodies;
mod blank_c_designated_macro_args;
mod blank_c_kernel_annotations;
mod blank_c_named_variadic_define_dots;
mod blank_c_parameterized_annotation_macros;
mod blank_c_prefixed_decl_macros;
mod blank_c_sandwiched_annotations;
mod blank_c_statement_macro_calls;
mod blank_c_trailing_param_attr_macros;
mod blank_c_type_keyword_args;
mod blank_c_unbalanced_conditional_branches;
mod blank_c_va_arg_type_args;
mod blank_code_points;
mod branch_shape;
mod c_statement_lines;
mod pre_parse_c;
mod rewrite_c_prefixed_decl_macro_initializers;
mod statement_macro_close;
mod statement_macro_head;

pub(crate) use blank_c_auto_inference::blank_c_auto_inference;
pub(crate) use blank_c_cplusplus_guard_bodies::blank_c_cplusplus_guard_bodies;
pub(crate) use blank_c_designated_macro_args::blank_c_designated_macro_args;
pub(crate) use blank_c_kernel_annotations::blank_c_kernel_annotations;
pub(crate) use blank_c_named_variadic_define_dots::blank_c_named_variadic_define_dots;
pub(crate) use blank_c_parameterized_annotation_macros::blank_c_parameterized_annotation_macros;
pub(crate) use blank_c_prefixed_decl_macros::blank_c_prefixed_decl_macros;
pub(crate) use blank_c_sandwiched_annotations::blank_c_sandwiched_annotations;
pub(crate) use blank_c_statement_macro_calls::blank_c_statement_macro_calls;
pub(crate) use blank_c_trailing_param_attr_macros::blank_c_trailing_param_attr_macros;
pub(crate) use blank_c_type_keyword_args::blank_c_type_keyword_args;
pub(crate) use blank_c_unbalanced_conditional_branches::blank_c_unbalanced_conditional_branches;
pub(crate) use blank_c_va_arg_type_args::blank_c_va_arg_type_args;
pub(crate) use blank_code_points::blank_code_points;
pub(crate) use branch_shape::branch_shape;
pub(crate) use c_statement_lines::c_statement_lines;
pub(crate) use pre_parse_c::pre_parse_c;
pub(crate) use rewrite_c_prefixed_decl_macro_initializers::rewrite_c_prefixed_decl_macro_initializers;
pub(crate) use statement_macro_close::statement_macro_close;
pub(crate) use statement_macro_head::statement_macro_head;

#[cfg(test)]
mod blank_c_auto_inference_tests;
#[cfg(test)]
mod blank_c_cplusplus_guard_bodies_tests;
#[cfg(test)]
mod blank_c_designated_macro_args_tests;
#[cfg(test)]
mod blank_c_kernel_annotations_tests;
#[cfg(test)]
mod blank_c_named_variadic_define_dots_tests;
#[cfg(test)]
mod blank_c_parameterized_annotation_macros_tests;
#[cfg(test)]
mod blank_c_prefixed_decl_macros_tests;
#[cfg(test)]
mod blank_c_sandwiched_annotations_tests;
#[cfg(test)]
mod blank_c_statement_macro_calls_tests;
#[cfg(test)]
mod blank_c_trailing_param_attr_macros_tests;
#[cfg(test)]
mod blank_c_type_keyword_args_tests;
#[cfg(test)]
mod blank_c_unbalanced_conditional_branches_tests;
#[cfg(test)]
mod blank_c_va_arg_type_args_tests;
#[cfg(test)]
mod blank_code_points_tests;
#[cfg(test)]
mod branch_shape_tests;
#[cfg(test)]
mod c_statement_lines_tests;
#[cfg(test)]
mod pre_parse_c_tests;
#[cfg(test)]
mod rewrite_c_prefixed_decl_macro_initializers_tests;
#[cfg(test)]
mod statement_macro_close_tests;
#[cfg(test)]
mod statement_macro_head_tests;
