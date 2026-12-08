//! A receiver's type, read from its declaration: a local or parameter in the function around the
//! call (fork `inferLocalReceiverType`, C#'s included; a Go one through its declaration in scope
//! too, `infer_go_local_receiver`; a PHP `$this->prop` through the property's declaration or
//! assignment, `php_property_type`), or a field or property of the class around it and its
//! supertypes (fork `inferMemberReceiverType`), and what a type parameter is bounded by (fork
//! `typeParameterBound`); and the Python receiver step that adds pytest fixtures, outside modules
//! and module globals (`python_receiver_call`).

mod angle_arguments;
mod binds_name_itself;
mod cfml_receiver_matcher;
mod class_head_supertypes;
mod class_member_lines;
mod class_member_lines_shared;
mod class_member_type;
mod class_type_parameters;
mod csharp_receiver_matcher;
mod dart_receiver_matcher;
mod enclosing_scope_start_line;
mod go_receiver_decl;
mod go_receiver_matcher;
mod head_type_arguments;
mod infer_go_local_receiver;
mod infer_local_receiver_evidence;
mod infer_local_receiver_reading;
mod infer_local_receiver_type;
mod infer_member_receiver_type;
mod is_member_class_kind;
mod is_member_typed_language;
mod js_receiver_matcher;
mod js_written_receiver_type;
mod lua_receiver_matcher;
mod member_line_text;
mod member_type_through_hierarchy;
mod normalize_inferred_type_name;
mod objc_receiver_matcher;
mod pascal_local_receiver_reading;
mod pascal_pointee;
mod pascal_receiver_matcher;
mod php_assigned_property_type;
mod php_property_type;
mod php_receiver_matcher;
mod python_receiver_call;
mod python_receiver_matcher;
mod ruby_receiver_matcher;
mod rust_receiver_matcher;
mod scannable;
mod swift_receiver_matcher;
mod type_parameter_bound;
mod type_parameter_bound_in;
pub(crate) use class_head_supertypes::class_head_supertypes;
pub(crate) use class_member_lines::class_member_lines;
pub(crate) use class_member_type::class_member_type;
pub(crate) use class_type_parameters::class_type_parameters;
pub(crate) use enclosing_scope_start_line::enclosing_scope_start_line;
pub(crate) use go_receiver_decl::GoReceiverDecl;
pub(crate) use infer_go_local_receiver::infer_go_local_receiver;
pub(crate) use infer_local_receiver_evidence::infer_local_receiver_evidence;
pub(crate) use infer_local_receiver_type::infer_local_receiver_type;
pub(crate) use infer_member_receiver_type::infer_member_receiver_type;
pub(crate) use is_member_typed_language::is_member_typed_language;
pub(crate) use js_written_receiver_type::js_written_receiver_type;
pub(crate) use python_receiver_call::python_receiver_call;
pub(crate) use type_parameter_bound::type_parameter_bound;
#[cfg(test)]
mod angle_arguments_tests;
#[cfg(test)]
mod binds_name_itself_tests;
#[cfg(test)]
mod cfml_receiver_matcher_tests;
#[cfg(test)]
mod class_head_supertypes_tests;
#[cfg(test)]
mod class_member_lines_tests;
#[cfg(test)]
mod class_member_lines_shared_tests;
#[cfg(test)]
mod class_member_type_tests;
#[cfg(test)]
mod class_type_parameters_tests;
#[cfg(test)]
mod csharp_receiver_matcher_tests;
#[cfg(test)]
mod dart_receiver_matcher_tests;
#[cfg(test)]
mod enclosing_scope_start_line_tests;
#[cfg(test)]
pub(crate) mod go_receiver_fixture;
#[cfg(test)]
mod go_receiver_matcher_tests;
#[cfg(test)]
mod head_type_arguments_tests;
#[cfg(test)]
mod infer_go_local_receiver_tests;
#[cfg(test)]
mod infer_local_receiver_evidence_tests;
#[cfg(test)]
mod infer_local_receiver_reading_tests;
#[cfg(test)]
mod infer_local_receiver_type_tests;
#[cfg(test)]
mod js_receiver_matcher_tests;
#[cfg(test)]
mod js_written_receiver_type_tests;
#[cfg(test)]
mod lua_receiver_matcher_tests;
#[cfg(test)]
mod infer_member_receiver_type_tests;
#[cfg(test)]
mod is_member_class_kind_tests;
#[cfg(test)]
mod is_member_typed_language_tests;
#[cfg(test)]
mod member_line_text_tests;
#[cfg(test)]
mod member_type_through_hierarchy_tests;
#[cfg(test)]
mod normalize_inferred_type_name_tests;
#[cfg(test)]
mod objc_receiver_matcher_tests;
#[cfg(test)]
mod pascal_local_receiver_reading_tests;
#[cfg(test)]
mod pascal_pointee_tests;
#[cfg(test)]
mod pascal_receiver_matcher_tests;
#[cfg(test)]
mod php_assigned_property_type_tests;
#[cfg(test)]
mod php_property_type_tests;
#[cfg(test)]
mod php_receiver_matcher_tests;
#[cfg(test)]
mod python_receiver_call_tests;
#[cfg(test)]
mod python_receiver_matcher_tests;
#[cfg(test)]
mod ruby_receiver_matcher_tests;
#[cfg(test)]
mod rust_receiver_matcher_tests;
#[cfg(test)]
mod scannable_tests;
#[cfg(test)]
mod swift_receiver_matcher_tests;
#[cfg(test)]
mod type_parameter_bound_in_tests;
#[cfg(test)]
mod type_parameter_bound_tests;
