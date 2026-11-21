//! Grammar-driven native extraction and the controlled context used by language hooks.

mod add_ref;
mod core_state;
mod create_node;
mod declarations;
mod declaration_kind;
mod dependencies;
mod docstring_for;
mod emit_import_binding_refs;
mod execution;
mod extract_call;
mod extract_callable;
mod extract_data_member;
mod extract_file_package;
mod extract_import;
mod extract_local_object;
mod extract_name;
mod extract_object_members;
mod extract_structure;
pub mod extract_tree_sitter;
pub mod extract_tree_sitter_timed;
pub mod extract_tree_sitter_with;
mod extract_type_annotations;
mod extract_type_refs_from_subtree;
mod extract_variable;
mod extractor_context;
mod filtered_docstring;
mod import_info;
mod initializer_signature;
mod inside_class;
mod is_owned_object_kind;
mod language_extractor;
mod language_hooks;
mod members_types;
mod metadata_hooks;
mod named_children;
mod node_extra;
mod owned_member;
mod owned_object;
mod owned_object_value;
mod parser_error_result;
mod pascal;
mod pop_scope;
mod position;
mod position_layer;
mod push_scope;
mod strip_quotes;
mod symbol_metadata;
mod visit_from_hook;
mod visit_function_body;
mod visit_node;
mod visit_parameter_defaults;
mod value_declarations;
mod walk_initializer;
mod walk_source;
mod walker_options;
pub use filtered_docstring::filtered_docstring;
pub(crate) use initializer_signature::initializer_signature;
pub(crate) use is_owned_object_kind::is_owned_object_kind;
pub(crate) use owned_member::owned_member;
pub(crate) use owned_object::owned_object;
#[cfg(test)]
mod extract_local_object_tests;
#[cfg(test)]
mod extract_object_members_tests;
#[cfg(test)]
mod filtered_docstring_tests;
#[cfg(test)]
mod initializer_signature_tests;
#[cfg(test)]
mod is_owned_object_kind_tests;
#[cfg(test)]
mod owned_member_tests;
#[cfg(test)]
mod owned_object_tests;
#[cfg(test)]
mod owned_object_value_tests;
pub(crate) use core_state::CppBraceState;
pub(crate) use core_state::DispatchOutcome;
pub(crate) use core_state::ExtractedNodeIndex;
pub(crate) use core_state::HookCaptureFrame;
pub use core_state::ImportHookOutcome;
pub(crate) use core_state::MemberForm;
pub(crate) use core_state::WalkedSyntaxIds;
pub(crate) use declaration_kind::declaration_kind;
pub(crate) use declarations::react_component_hoc;
pub(crate) use declarations::swift_property_info;
pub(crate) use docstring_for::docstring_for;
pub(crate) use execution::rust_impl_type_name;
pub(crate) use execution::{dart_misparsed_generic_call, dart_prev_named, dart_receiver_of, is_dart_type_name};
pub use execution::strip_vb_type_args;
pub use execution::{is_word_name, RUST_RECEIVER_CHAIN_MAX_LINKS};
pub(crate) use members_types::dart_type_alias_name;
pub use members_types::C_CLASS_LIKE_SPECIFIERS;
pub(crate) use extract_name::extract_name;
pub use extract_tree_sitter::extract_tree_sitter;
pub use extract_tree_sitter_timed::extract_tree_sitter_timed;
pub use extract_tree_sitter_with::extract_tree_sitter_with;
pub use extractor_context::ExtractorContext;
pub use import_info::ImportInfo;
pub use language_extractor::LanguageExtractor;
pub use language_hooks::LanguageHooks;
pub use metadata_hooks::MetadataHooks;
pub use node_extra::NodeExtra;
pub use position_layer::{parse_source, OffsetMap, ParseEncoding, PositionLayer, WalkSource};
pub(crate) use parser_error_result::parser_error_result;
pub use named_children::named_children;
pub use strip_quotes::strip_quotes;
pub(crate) use symbol_metadata::symbol_metadata;
pub use walker_options::WalkerOptions;
#[cfg(test)]
mod named_children_tests;
#[cfg(test)]
mod strip_quotes_tests;
#[cfg(test)]
mod add_ref_tests;
#[cfg(test)]
mod callable_test_support;
#[cfg(test)]
mod create_node_tests;
#[cfg(test)]
mod declaration_kind_tests;
#[cfg(test)]
mod docstring_for_tests;
#[cfg(test)]
mod emit_import_binding_refs_tests;
#[cfg(test)]
mod extract_call_tests;
#[cfg(test)]
mod extract_callable_tests;
#[cfg(test)]
mod extract_data_member_tests;
#[cfg(test)]
mod extract_file_package_tests;
#[cfg(test)]
mod extract_import_tests;
#[cfg(test)]
mod extract_name_tests;
#[cfg(test)]
mod extract_structure_tests;
#[cfg(test)]
mod extract_tree_sitter_tests;
#[cfg(test)]
mod extract_tree_sitter_with_tests;
#[cfg(test)]
mod extract_type_annotations_tests;
#[cfg(test)]
mod extract_type_refs_from_subtree_tests;
#[cfg(test)]
mod extract_variable_tests;
#[cfg(test)]
mod extractor_context_tests;
#[cfg(test)]
mod inside_class_tests;
#[cfg(test)]
mod language_extractor_tests;
#[cfg(test)]
mod language_hooks_tests;
#[cfg(test)]
mod metadata_hooks_tests;
#[cfg(test)]
mod parser_error_result_tests;
#[cfg(test)]
mod pop_scope_tests;
#[cfg(test)]
mod position_tests;
#[cfg(test)]
mod push_scope_tests;
#[cfg(test)]
mod rust_test_extractor;
#[cfg(test)]
mod symbol_metadata_tests;
#[cfg(test)]
mod test_context;
#[cfg(test)]
mod test_support;
#[cfg(test)]
mod tree_sitter_extractor_tests;
#[cfg(test)]
mod visit_from_hook_tests;
#[cfg(test)]
mod visit_function_body_tests;
#[cfg(test)]
mod visit_node_tests;
#[cfg(test)]
mod visit_parameter_defaults_tests;
#[cfg(test)]
mod walk_initializer_tests;
#[cfg(test)]
mod walk_source_tests;
#[cfg(test)]
mod vbnet_test_support;
