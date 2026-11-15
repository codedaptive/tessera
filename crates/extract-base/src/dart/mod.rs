//! Dart's walker mappings, hooks and metadata, from languages/dart.ts at 4fdda779.

mod dart_bare_call;
mod dart_callee;
mod dart_callee_of_arg_part;
mod dart_child;
mod dart_constructor_signature;
mod dart_ctor_info;
mod dart_enclosing_type_name;
mod dart_extractor;
mod dart_hooks;
mod dart_in_misparsed_generic_call;
mod dart_inner_signature;
mod dart_language;
mod dart_member_read;
mod dart_metadata;
mod dart_next_named;
mod dart_return_type;
mod dart_selector_member;
mod dart_signature;
mod dart_type_arguments_receiver;
mod dart_uri_text;
mod extract_dart_constant;
mod extract_dart_import;
mod is_dart_bodiless_ctor;
mod is_dart_call_selector;
mod is_dart_field_or_top_level_entry;
mod is_dart_member_body;
mod link_dart_declared_types;

pub use dart_extractor::DartExtractor;

#[cfg(test)]
mod parse_dart;
#[cfg(test)]
mod dart_child_tests;
#[cfg(test)]
mod dart_constructor_signature_tests;
#[cfg(test)]
mod dart_ctor_info_tests;
#[cfg(test)]
mod dart_enclosing_type_name_tests;
#[cfg(test)]
mod dart_extractor_tests;
#[cfg(test)]
mod dart_hooks_tests;
#[cfg(test)]
mod dart_inner_signature_tests;
#[cfg(test)]
mod dart_language_tests;
#[cfg(test)]
mod dart_metadata_tests;
#[cfg(test)]
mod dart_return_type_tests;
#[cfg(test)]
mod dart_signature_tests;
#[cfg(test)]
mod dart_uri_text_tests;
#[cfg(test)]
mod extract_dart_constant_tests;
#[cfg(test)]
mod extract_dart_import_tests;
#[cfg(test)]
mod is_dart_bodiless_ctor_tests;
#[cfg(test)]
mod is_dart_field_or_top_level_entry_tests;
#[cfg(test)]
mod dart_bare_call_tests;
#[cfg(test)]
mod dart_callee_tests;
#[cfg(test)]
mod dart_callee_of_arg_part_tests;
#[cfg(test)]
mod dart_in_misparsed_generic_call_tests;
#[cfg(test)]
mod dart_member_read_tests;
#[cfg(test)]
mod dart_next_named_tests;
#[cfg(test)]
mod dart_selector_member_tests;
#[cfg(test)]
mod dart_type_arguments_receiver_tests;
#[cfg(test)]
mod is_dart_call_selector_tests;
#[cfg(test)]
mod is_dart_member_body_tests;
#[cfg(test)]
mod link_dart_declared_types_tests;
