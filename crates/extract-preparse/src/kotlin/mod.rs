//! Kotlin's error-recovering language extractor, matching `kotlinExtractor` in languages/kotlin.ts at 4fdda779.
//! It lives here to use `pre_parse`, whose Kotlin rewrites keep the grammar from dropping classes.

mod extract_kotlin_return_type;
mod fun_interface_name;
mod is_error_class_body;
mod is_fun_interface_node;
mod kotlin_accessor_owner;
mod kotlin_binding_is_val;
mod kotlin_extractor;
mod kotlin_following_accessors;
mod kotlin_hooks;
mod kotlin_language;
mod kotlin_metadata;
mod kotlin_property_initializers;
mod kotlin_property_kind;
mod kotlin_property_name;
mod kotlin_receiver_type;
mod kotlin_resolve_body;
mod kotlin_signature;
mod kotlin_visibility;
mod visit_kotlin_fun_interface;
mod visit_kotlin_property;

pub use kotlin_extractor::KotlinExtractor;

#[cfg(test)]
mod kotlin_test_support;

#[cfg(test)]
mod extract_kotlin_return_type_tests;
#[cfg(test)]
mod fun_interface_name_tests;
#[cfg(test)]
mod is_error_class_body_tests;
#[cfg(test)]
mod is_fun_interface_node_tests;
#[cfg(test)]
mod kotlin_accessor_owner_tests;
#[cfg(test)]
mod kotlin_binding_is_val_tests;
#[cfg(test)]
mod kotlin_extractor_tests;
#[cfg(test)]
mod kotlin_following_accessors_tests;
#[cfg(test)]
mod kotlin_hooks_tests;
#[cfg(test)]
mod kotlin_language_tests;
#[cfg(test)]
mod kotlin_metadata_tests;
#[cfg(test)]
mod kotlin_property_initializers_tests;
#[cfg(test)]
mod kotlin_property_kind_tests;
#[cfg(test)]
mod kotlin_property_name_tests;
#[cfg(test)]
mod kotlin_receiver_type_tests;
#[cfg(test)]
mod kotlin_resolve_body_tests;
#[cfg(test)]
mod kotlin_signature_tests;
#[cfg(test)]
mod kotlin_visibility_tests;
#[cfg(test)]
mod visit_kotlin_fun_interface_tests;
#[cfg(test)]
mod visit_kotlin_property_tests;
