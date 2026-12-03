//! Member calls through their receiver (fork `matchMethodCall`): a typed receiver, a class receiver, the JS-family and
//! outside-type gates, a receiver named after a class, then a guess by the method's name; and the receiver-word
//! helpers the guesses share.
//!
//! Past 150 lines only by the `#[cfg(test)]` declarations of its sibling test files (the charter's Tests section);
//! the bridge itself is 94 lines.

mod capitalized_receiver_strategy;
mod class_receiver_strategy;
mod class_strategy_method;
mod csharp_std_method_name;
mod dart_std_method_name;
mod declared_supertypes;
mod es5_prototype_method;
mod find_own_method;
mod flat_word;
mod go_field_chain_call;
mod go_member_function_ref;
mod go_std_method_name;
mod go_typed_receiver_call;
mod inherited_class_method;
mod is_foreign_receiver_self_loop;
mod is_imported_module_receiver;
mod is_kotlin_extension_in_scope;
mod is_kotlin_number_bitwise;
mod is_method_owner_kind;
mod is_react_lifecycle_method;
mod is_sender_receiver;
mod is_swift_std_name_kept;
mod is_std_method_name;
mod is_undeclared_type_name;
mod is_unnamed_test_double;
mod is_vue_component_method;
mod is_word;
mod js_builtin_methods;
mod js_file_assigns_member;
mod js_leading_identifier;
mod keeps_type_receiver_open;
mod kotlin_file_scope;
mod kotlin_std_method_name;
mod match_go_package_value_call;
mod match_go_stdlib_named_local_call;
mod match_method_call;
mod match_new_receiver_call;
mod method_name_candidates;
mod method_name_strategy;
mod names_external_type;
mod names_owner_type;
mod new_receiver_class;
mod new_receiver_shape;
mod objc_lone_guess_allowed;
mod objc_receiver_call;
mod owner_name;
mod php_lone_guess_allowed;
mod python_std_method_name;
mod reachable_classes;
mod receiver_link;
mod receiver_name_guesses;
mod receiver_names_owner;
mod receiver_word_guess;
mod ruby_std_method_name;
mod rust_shared_receiver_call;
mod rust_std_method_name;
mod says_test_double;
mod scala_std_method_name;
mod shares_receiver_word;
mod split_camel_case;
mod split_method_ref;
mod split_ruby_method_ref;
mod ts_imported_type_file;
mod ts_outside_type_declaration;
mod typed_receiver_call;
mod untyped_lone_guess_allowed;
mod vbnet_std_method_name;
pub(crate) use capitalized_receiver_strategy::capitalized_receiver_strategy;
pub(crate) use class_receiver_strategy::class_receiver_strategy;
pub(crate) use declared_supertypes::declared_supertypes;
pub(crate) use go_field_chain_call::go_field_chain_call;
pub(crate) use go_member_function_ref::go_member_function_ref;
pub(crate) use go_typed_receiver_call::go_typed_receiver_call;
pub use is_std_method_name::is_std_method_name;
pub(crate) use is_undeclared_type_name::is_undeclared_type_name;
pub(crate) use is_word::is_word;
pub(crate) use keeps_type_receiver_open::keeps_type_receiver_open;
pub(crate) use kotlin_file_scope::KotlinFileScope;
pub(crate) use match_go_package_value_call::match_go_package_value_call;
pub(crate) use match_go_stdlib_named_local_call::match_go_stdlib_named_local_call;
pub(crate) use match_method_call::match_method_call;
pub(crate) use match_new_receiver_call::match_new_receiver_call;
pub(crate) use method_name_strategy::method_name_strategy;
pub(crate) use names_external_type::names_external_type;
pub(crate) use objc_receiver_call::objc_receiver_call;
pub(crate) use receiver_name_guesses::receiver_name_guesses;
pub(crate) use rust_std_method_name::rust_std_method_name;
pub(crate) use shares_receiver_word::shares_receiver_word;
pub(crate) use split_camel_case::split_camel_case;
pub(crate) use split_method_ref::split_method_ref;
pub(crate) use split_ruby_method_ref::split_ruby_method_ref;
pub(crate) use ts_imported_type_file::ts_imported_type_file;
pub(crate) use ts_outside_type_declaration::ts_outside_type_declaration;
pub(crate) use typed_receiver_call::typed_receiver_call;
#[cfg(test)]
mod capitalized_receiver_strategy_supertypes_tests;
#[cfg(test)]
mod capitalized_receiver_strategy_tests;
#[cfg(test)]
mod class_receiver_strategy_supertypes_tests;
#[cfg(test)]
mod class_receiver_strategy_tests;
#[cfg(test)]
mod class_strategy_method_tests;
#[cfg(test)]
mod csharp_std_method_name_tests;
#[cfg(test)]
mod dart_std_method_name_tests;
#[cfg(test)]
mod declared_supertypes_tests;
#[cfg(test)]
mod es5_prototype_method_tests;
#[cfg(test)]
mod find_own_method_tests;
#[cfg(test)]
mod flat_word_tests;
#[cfg(test)]
mod go_field_chain_call_tests;
#[cfg(test)]
mod go_member_function_ref_tests;
#[cfg(test)]
mod go_std_method_name_tests;
#[cfg(test)]
mod go_typed_receiver_call_tests;
#[cfg(test)]
mod inherited_class_method_tests;
#[cfg(test)]
mod is_foreign_receiver_self_loop_tests;
#[cfg(test)]
mod is_imported_module_receiver_tests;
#[cfg(test)]
mod is_kotlin_extension_in_scope_tests;
#[cfg(test)]
mod is_kotlin_number_bitwise_tests;
#[cfg(test)]
mod is_method_owner_kind_tests;
#[cfg(test)]
mod is_react_lifecycle_method_tests;
#[cfg(test)]
mod is_sender_receiver_tests;
#[cfg(test)]
mod is_swift_std_name_kept_tests;
#[cfg(test)]
mod is_std_method_name_tests;
#[cfg(test)]
mod is_undeclared_type_name_tests;
#[cfg(test)]
mod is_unnamed_test_double_tests;
#[cfg(test)]
mod is_vue_component_method_tests;
#[cfg(test)]
mod is_word_tests;
#[cfg(test)]
mod js_builtin_methods_tests;
#[cfg(test)]
mod js_file_assigns_member_tests;
#[cfg(test)]
mod js_leading_identifier_tests;
#[cfg(test)]
mod keeps_type_receiver_open_tests;
#[cfg(test)]
mod kotlin_file_scope_tests;
#[cfg(test)]
mod kotlin_std_method_name_tests;
#[cfg(test)]
mod match_go_package_value_call_tests;
#[cfg(test)]
mod match_go_stdlib_named_local_call_tests;
#[cfg(test)]
mod match_method_call_tests;
#[cfg(test)]
mod match_new_receiver_call_tests;
#[cfg(test)]
mod method_name_candidates_tests;
#[cfg(test)]
mod method_name_strategy_tests;
#[cfg(test)]
mod names_external_type_tests;
#[cfg(test)]
mod names_owner_type_tests;
#[cfg(test)]
mod new_receiver_class_tests;
#[cfg(test)]
mod new_receiver_shape_tests;
#[cfg(test)]
mod objc_lone_guess_allowed_tests;
#[cfg(test)]
mod objc_receiver_call_tests;
#[cfg(test)]
mod owner_name_tests;
#[cfg(test)]
mod php_lone_guess_allowed_tests;
#[cfg(test)]
mod python_std_method_name_tests;
#[cfg(test)]
mod reachable_classes_tests;
#[cfg(test)]
mod receiver_link_tests;
#[cfg(test)]
mod receiver_name_guesses_tests;
#[cfg(test)]
mod receiver_names_owner_tests;
#[cfg(test)]
mod receiver_word_guess_tests;
#[cfg(test)]
mod ruby_std_method_name_tests;
#[cfg(test)]
mod rust_shared_receiver_call_tests;
#[cfg(test)]
mod rust_std_method_name_tests;
#[cfg(test)]
mod says_test_double_tests;
#[cfg(test)]
mod scala_std_method_name_tests;
#[cfg(test)]
mod shares_receiver_word_tests;
#[cfg(test)]
mod split_camel_case_tests;
#[cfg(test)]
mod split_method_ref_tests;
#[cfg(test)]
mod split_ruby_method_ref_tests;
#[cfg(test)]
mod ts_imported_type_file_tests;
#[cfg(test)]
mod ts_outside_type_declaration_tests;
#[cfg(test)]
mod typed_receiver_call_tests;
#[cfg(test)]
mod untyped_lone_guess_allowed_tests;
#[cfg(test)]
mod vbnet_std_method_name_tests;
