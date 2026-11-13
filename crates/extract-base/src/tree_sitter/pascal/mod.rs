//! The walker's Pascal-only paths (fork tree-sitter.ts:8949-10230 at 4fdda779), reached through the dispatch guard.
//!
//! Past the 150-line limit by the lead's allowance (charter rule 3): this bridge holds declarations only, one line
//! per file and two per test module, for the fork's one Pascal block of about fifty methods and helpers, each in its
//! own file with its sibling test (rule 1, rule 5). Splitting it would scatter one fork block across folders.

mod declare_pascal_inline;
mod declare_pascal_local;
mod extract_pascal_call;
mod extract_pascal_const;
mod extract_pascal_decl_type;
mod extract_pascal_def_proc;
mod extract_pascal_free_routine;
mod extract_pascal_inheritance;
mod extract_pascal_member;
mod extract_pascal_module;
mod extract_pascal_nested_routine;
mod extract_pascal_parenless_call;
mod extract_pascal_parenless_name;
mod extract_pascal_receiver_call;
mod extract_pascal_receiver_calls;
mod extract_pascal_uses;
mod extract_pascal_vars;
mod flush_pascal_reads;
mod is_delphi_type_name;
mod is_js_word;
mod is_pascal_data_name;
mod is_pascal_header_name;
mod learn_pascal_variable;
mod pascal_assigned_to;
mod pascal_assignment_target;
mod pascal_chain_links;
mod pascal_data_names;
mod pascal_dotted_callee;
mod pascal_identifier_path;
mod pascal_js_space;
mod pascal_local_type;
mod pascal_local_type_name;
mod pascal_method_index;
mod pascal_name_mode;
mod pascal_name_scope;
mod pascal_named_child;
mod pascal_not_routines;
mod pascal_read;
mod pascal_routine_locals;
mod pascal_routine_type;
mod pascal_scope;
mod pascal_scope_at;
mod pascal_signature;
mod pascal_source_lines;
mod pascal_system_names;
mod pascal_text_header;
mod pascal_text_routine;
mod pascal_tree_broken;
mod pascal_type_name;
mod pascal_walk_state;
mod push_pascal_chain_call;
mod read_pascal_text_declarations;
mod read_pascal_text_routines;
mod strip_angle_groups;
mod truncate_at_angle;
mod visit_pascal_block;
mod visit_pascal_node;
mod visit_pascal_outer_block;
mod walk_pascal_routine;
pub(crate) use is_delphi_type_name::is_delphi_type_name;
pub(crate) use is_js_word::is_js_word;
pub(crate) use is_pascal_data_name::is_pascal_data_name;
pub(crate) use pascal_assigned_to::PascalAssignedTo;
pub(crate) use pascal_js_space::PASCAL_JS_SPACE;
pub(crate) use pascal_name_scope::PascalNameScope;
pub(crate) use pascal_named_child::pascal_named_child;
pub(crate) use pascal_not_routines::is_pascal_not_routine;
pub(crate) use pascal_read::PascalRead;
pub(crate) use pascal_routine_type::PASCAL_ROUTINE_TYPE;
pub(crate) use pascal_scope::PascalScope;
pub(crate) use pascal_system_names::is_pascal_system_name;
pub(crate) use pascal_text_header::PASCAL_TEXT_HEADER;
pub(crate) use pascal_text_routine::PascalTextRoutine;
pub(crate) use pascal_walk_state::PascalWalkState;
pub(crate) use read_pascal_text_declarations::read_pascal_text_declarations;
pub(crate) use strip_angle_groups::strip_angle_groups;
pub(crate) use truncate_at_angle::truncate_at_angle;
#[cfg(test)]
mod pascal_test_extractor_tests_support;
#[cfg(test)]
mod extract_pascal_decl_type_tests;
#[cfg(test)]
mod extract_pascal_inheritance_tests;
#[cfg(test)]
mod extract_pascal_uses_tests;
#[cfg(test)]
mod extract_pascal_const_tests;
#[cfg(test)]
mod extract_pascal_def_proc_tests;
#[cfg(test)]
mod extract_pascal_call_tests;
#[cfg(test)]
mod walk_pascal_routine_tests;
#[cfg(test)]
mod visit_pascal_node_tests;
#[cfg(test)]
mod pascal_probe_tests_support;
#[cfg(test)]
mod pascal_system_names_tests;
#[cfg(test)]
mod pascal_named_child_tests;
#[cfg(test)]
mod strip_angle_groups_tests;
#[cfg(test)]
mod truncate_at_angle_tests;
#[cfg(test)]
mod pascal_type_name_tests;
#[cfg(test)]
mod pascal_local_type_name_tests;
#[cfg(test)]
mod declare_pascal_local_tests;
#[cfg(test)]
mod pascal_routine_locals_tests;
#[cfg(test)]
mod declare_pascal_inline_tests;
#[cfg(test)]
mod extract_pascal_module_tests;
#[cfg(test)]
mod extract_pascal_vars_tests;
#[cfg(test)]
mod extract_pascal_member_tests;
#[cfg(test)]
mod extract_pascal_nested_routine_tests;
#[cfg(test)]
mod visit_pascal_block_tests;
#[cfg(test)]
mod visit_pascal_outer_block_tests;
#[cfg(test)]
mod pascal_signature_tests;
#[cfg(test)]
mod pascal_method_index_tests;
#[cfg(test)]
mod extract_pascal_free_routine_tests;
#[cfg(test)]
mod pascal_dotted_callee_tests;
#[cfg(test)]
mod pascal_walk_state_tests;
#[cfg(test)]
mod flush_pascal_reads_tests;
#[cfg(test)]
mod learn_pascal_variable_tests;
#[cfg(test)]
mod is_pascal_header_name_tests;
#[cfg(test)]
mod extract_pascal_parenless_call_tests;
#[cfg(test)]
mod extract_pascal_parenless_name_tests;
#[cfg(test)]
mod extract_pascal_receiver_calls_tests;
#[cfg(test)]
mod extract_pascal_receiver_call_tests;
#[cfg(test)]
mod push_pascal_chain_call_tests;
#[cfg(test)]
mod pascal_reference_rows_tests_support;
#[cfg(test)]
mod pascal_not_routines_tests;
#[cfg(test)]
mod is_pascal_data_name_tests;
#[cfg(test)]
mod is_delphi_type_name_tests;
#[cfg(test)]
mod is_js_word_tests;
#[cfg(test)]
mod pascal_js_space_tests;
#[cfg(test)]
mod pascal_text_header_tests;
#[cfg(test)]
mod pascal_tree_broken_tests;
#[cfg(test)]
mod pascal_source_lines_tests;
#[cfg(test)]
mod read_pascal_text_declarations_tests;
#[cfg(test)]
mod read_pascal_text_routines_tests;
#[cfg(test)]
mod pascal_scope_at_tests;
#[cfg(test)]
mod pascal_local_type_tests;
#[cfg(test)]
mod pascal_identifier_path_tests;
#[cfg(test)]
mod pascal_chain_links_tests;
#[cfg(test)]
mod pascal_data_names_tests;
#[cfg(test)]
mod pascal_name_mode_tests;
#[cfg(test)]
mod pascal_assignment_target_tests;
