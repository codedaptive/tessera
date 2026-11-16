//! Generic dependency capture, normalization and whole-file finalization.

mod binding_names;
mod candidate_values;
mod capture_fn_refs;
mod capture_mode;
mod capture_value_scope;
mod dependency_state;
mod extract_anonymous_class;
mod extract_decorators;
mod extract_inheritance;
mod extract_instantiation;
mod extract_variable_type_annotation;
mod flush_fn_refs;
mod flush_value_refs;
mod fn_ref_candidate;
mod fn_ref_rule;
mod fn_ref_spec;
mod function_ref_spec;
mod go_local_binding;
mod go_ref_scope;
mod instantiation_target;
mod is_instantiation;
mod is_vbnet_constructor_shaped_array_creation;
mod normalize_fn_value;
mod normalize_member_ref;
mod normalize_php_ref;
mod normalize_ruby_ref;
mod normalize_special;
mod scan_fn_refs;
mod type_annotations_enabled;
mod value_ref_scope;
mod value_refs_enabled;
pub(crate) use binding_names::binding_names;
pub(crate) use candidate_values::candidate_values;
pub(crate) use capture_mode::CaptureMode;
pub(crate) use dependency_state::DependencyState;
pub(crate) use fn_ref_candidate::FnRefCandidate;
pub(crate) use fn_ref_rule::fn_ref_rule;
pub(crate) use fn_ref_spec::FnRefSpec;
pub(crate) use function_ref_spec::function_ref_spec;
pub(crate) use go_local_binding::go_local_binding;
pub(crate) use go_ref_scope::go_ref_scope;
pub(crate) use instantiation_target::instantiation_target;
pub(crate) use is_instantiation::is_instantiation;
pub(crate) use is_vbnet_constructor_shaped_array_creation::is_vbnet_constructor_shaped_array_creation;
#[cfg(test)]
mod extract_anonymous_class_tests;
#[cfg(test)]
mod instantiation_target_tests;
pub(crate) use normalize_fn_value::normalize_fn_value;
pub(crate) use normalize_member_ref::normalize_member_ref;
pub(crate) use normalize_php_ref::normalize_php_ref;
pub(crate) use normalize_ruby_ref::normalize_ruby_ref;
pub(crate) use normalize_special::normalize_special;
pub(crate) use type_annotations_enabled::type_annotations_enabled;
pub(crate) use value_ref_scope::ValueRefScope;
pub(crate) use value_refs_enabled::value_refs_enabled;
#[cfg(test)]
mod binding_names_tests;
#[cfg(test)]
mod candidate_values_tests;
#[cfg(test)]
mod capture_fn_refs_tests;
#[cfg(test)]
mod capture_value_scope_tests;
#[cfg(test)]
mod extract_decorators_tests;
#[cfg(test)]
mod extract_inheritance_tests;
#[cfg(test)]
mod extract_instantiation_tests;
#[cfg(test)]
mod extract_variable_type_annotation_tests;
#[cfg(test)]
mod flush_fn_refs_tests;
#[cfg(test)]
mod flush_value_refs_tests;
#[cfg(test)]
mod fn_ref_rule_tests;
#[cfg(test)]
mod function_ref_spec_tests;
#[cfg(test)]
mod go_local_binding_tests;
#[cfg(test)]
mod go_ref_scope_tests;
#[cfg(test)]
mod is_instantiation_tests;
#[cfg(test)]
mod is_vbnet_constructor_shaped_array_creation_tests;
#[cfg(test)]
mod normalize_fn_value_tests;
#[cfg(test)]
mod normalize_member_ref_tests;
#[cfg(test)]
mod normalize_php_ref_tests;
#[cfg(test)]
mod normalize_ruby_ref_tests;
#[cfg(test)]
mod normalize_special_tests;
#[cfg(test)]
mod scan_fn_refs_tests;
#[cfg(test)]
pub(super) mod test_support;
#[cfg(test)]
mod type_annotations_enabled_tests;
#[cfg(test)]
mod value_refs_enabled_tests;
