//! Pascal scope (fork `src/resolution/pascal-scope.ts`): the per-run memo, the case-insensitive name index, a unit's
//! files, includes and used units, classes and their hierarchies, declared types, routine headers in the text, and
//! the scope lookups, and on them the parenless matcher (`match_parenless_ref`), the answer for a built-in's name
//! (`pascal_built_in_answer`, from the fork's System and nested call steps, `match_pascal_system_call` and
//! `match_pascal_nested_call`) and the call gate (`gate_pascal_call`) the resolver runs.

mod ancestors_of;
mod assigned_routine_type;
mod blank_pascal_comments;
mod class_by_qualified_name;
mod class_named;
mod class_of_call;
mod class_of_routine;
mod declaration_in_scope;
mod declared_forward;
mod declared_in_routine;
mod declared_under_condition;
mod declared_type_text;
mod file_outline;
mod find_word;
mod gate_pascal_call;
mod head_of;
mod header_class_at;
mod is_bare_call;
mod is_class_kind;
mod is_data_kind;
mod is_nested_routine;
mod is_pascal_built_in;
mod is_pascal_parenless_ref;
mod is_pascal_source;
mod is_procedural_data;
mod is_routine;
mod line_text;
mod longest_declaration;
mod match_parenless_ref;
mod match_pascal_nested_call;
mod match_pascal_system_call;
mod member_at_path;
mod member_in_hierarchy;
mod member_through_path;
mod nearest_file;
mod needs_arguments;
mod nested_routine_in_scope;
mod own_unit_declaration;
mod own_unit_files;
mod owner_of;
mod parenless_mode;
mod parse_parenless;
mod pascal_built_in_answer;
mod pascal_file_outline;
mod pascal_headers;
mod pascal_includer_of;
mod pascal_includes_of;
mod pascal_memo;
mod pascal_memo_clear;
mod pascal_name_index;
mod pascal_named;
mod pascal_project_files;
mod pascal_routine_names;
mod pascal_source_files;
mod pascal_supertypes;
mod path_head;
mod path_member;
mod routine_header;
mod routine_header_at;
mod routine_keyword;
mod returns_routine_type;
mod routine_result_type;
mod routine_type_verdict;
mod scope_found;
mod strip_generic_args;
mod type_of_member;
mod unit_declaration;
mod unit_file_named;
mod unit_files_of;
mod used_unit_files;
mod yields_value;

pub(crate) use pascal_memo::PascalMemo;
pub(super) use gate_pascal_call::gate_pascal_call;
pub(super) use is_pascal_parenless_ref::is_pascal_parenless_ref;
pub(super) use match_parenless_ref::match_parenless_ref;
pub(super) use pascal_built_in_answer::pascal_built_in_answer;

use ancestors_of::ancestors_of;
use assigned_routine_type::assigned_routine_type;
use blank_pascal_comments::blank_pascal_comments;
use class_by_qualified_name::class_by_qualified_name;
use class_named::class_named;
use class_of_call::class_of_call;
use class_of_routine::class_of_routine;
use declaration_in_scope::declaration_in_scope;
use declared_forward::declared_forward;
use declared_in_routine::declared_in_routine;
use declared_under_condition::declared_under_condition;
use declared_type_text::declared_type_text;
use file_outline::FileOutline;
use find_word::find_word;
use head_of::head_of;
use header_class_at::header_class_at;
use is_bare_call::is_bare_call;
use is_class_kind::is_class_kind;
use is_data_kind::is_data_kind;
use is_nested_routine::is_nested_routine;
use is_pascal_built_in::is_pascal_built_in;
use is_pascal_source::is_pascal_source;
use is_procedural_data::is_procedural_data;
use is_routine::is_routine;
use line_text::line_text;
use longest_declaration::longest_declaration;
use match_pascal_nested_call::match_pascal_nested_call;
use match_pascal_system_call::match_pascal_system_call;
use member_at_path::member_at_path;
use member_in_hierarchy::member_in_hierarchy;
use member_through_path::member_through_path;
use nearest_file::nearest_file;
use needs_arguments::needs_arguments;
use nested_routine_in_scope::nested_routine_in_scope;
use own_unit_declaration::own_unit_declaration;
use own_unit_files::own_unit_files;
use owner_of::owner_of;
use parenless_mode::ParenlessMode;
use parse_parenless::{parse_parenless, ParenlessRef};
use pascal_file_outline::pascal_file_outline;
use pascal_headers::pascal_headers;
use pascal_includer_of::pascal_includer_of;
use pascal_includes_of::pascal_includes_of;
use pascal_name_index::pascal_name_index;
use pascal_named::pascal_named;
use pascal_project_files::pascal_project_files;
use pascal_routine_names::pascal_routine_names;
use pascal_source_files::pascal_source_files;
use pascal_supertypes::pascal_supertypes;
use path_head::PathHead;
use path_member::PathMember;
use routine_header::RoutineHeader;
use routine_header_at::routine_header_at;
use routine_keyword::routine_keyword;
use returns_routine_type::returns_routine_type;
use routine_result_type::routine_result_type;
use routine_type_verdict::routine_type_verdict;
use scope_found::ScopeFound;
use strip_generic_args::strip_generic_args;
use type_of_member::type_of_member;
use unit_declaration::unit_declaration;
use unit_file_named::unit_file_named;
use unit_files_of::unit_files_of;
use used_unit_files::used_unit_files;
use yields_value::yields_value;

#[cfg(test)]
mod pascal_fixture;
#[cfg(test)]
mod ancestors_of_tests;
#[cfg(test)]
mod assigned_routine_type_tests;
#[cfg(test)]
mod blank_pascal_comments_tests;
#[cfg(test)]
mod class_by_qualified_name_tests;
#[cfg(test)]
mod class_named_tests;
#[cfg(test)]
mod class_of_call_tests;
#[cfg(test)]
mod class_of_routine_tests;
#[cfg(test)]
mod declaration_in_scope_tests;
#[cfg(test)]
mod declared_forward_tests;
#[cfg(test)]
mod declared_in_routine_tests;
#[cfg(test)]
mod declared_under_condition_tests;
#[cfg(test)]
mod declared_type_text_tests;
#[cfg(test)]
mod find_word_tests;
#[cfg(test)]
mod gate_pascal_call_tests;
#[cfg(test)]
mod head_of_tests;
#[cfg(test)]
mod header_class_at_tests;
#[cfg(test)]
mod is_bare_call_tests;
#[cfg(test)]
mod is_class_kind_tests;
#[cfg(test)]
mod is_data_kind_tests;
#[cfg(test)]
mod is_nested_routine_tests;
#[cfg(test)]
mod is_pascal_built_in_tests;
#[cfg(test)]
mod is_pascal_parenless_ref_tests;
#[cfg(test)]
mod is_pascal_source_tests;
#[cfg(test)]
mod is_procedural_data_tests;
#[cfg(test)]
mod is_routine_tests;
#[cfg(test)]
mod line_text_tests;
#[cfg(test)]
mod longest_declaration_tests;
#[cfg(test)]
mod match_parenless_ref_tests;
#[cfg(test)]
mod match_pascal_nested_call_tests;
#[cfg(test)]
mod match_pascal_system_call_tests;
#[cfg(test)]
mod member_at_path_tests;
#[cfg(test)]
mod member_in_hierarchy_tests;
#[cfg(test)]
mod member_through_path_tests;
#[cfg(test)]
mod nearest_file_tests;
#[cfg(test)]
mod needs_arguments_tests;
#[cfg(test)]
mod nested_routine_in_scope_tests;
#[cfg(test)]
mod own_unit_declaration_tests;
#[cfg(test)]
mod own_unit_files_tests;
#[cfg(test)]
mod owner_of_tests;
#[cfg(test)]
mod parse_parenless_tests;
#[cfg(test)]
mod pascal_built_in_answer_tests;
#[cfg(test)]
mod pascal_file_outline_tests;
#[cfg(test)]
mod pascal_headers_tests;
#[cfg(test)]
mod pascal_includer_of_tests;
#[cfg(test)]
mod pascal_includes_of_tests;
#[cfg(test)]
mod pascal_memo_clear_tests;
#[cfg(test)]
mod pascal_name_index_tests;
#[cfg(test)]
mod pascal_named_tests;
#[cfg(test)]
mod pascal_project_files_tests;
#[cfg(test)]
mod pascal_routine_names_tests;
#[cfg(test)]
mod pascal_source_files_tests;
#[cfg(test)]
mod pascal_supertypes_tests;
#[cfg(test)]
mod routine_header_at_tests;
#[cfg(test)]
mod routine_keyword_tests;
#[cfg(test)]
mod returns_routine_type_tests;
#[cfg(test)]
mod routine_result_type_tests;
#[cfg(test)]
mod routine_type_verdict_tests;
#[cfg(test)]
mod strip_generic_args_tests;
#[cfg(test)]
mod type_of_member_tests;
#[cfg(test)]
mod unit_declaration_tests;
#[cfg(test)]
mod unit_file_named_tests;
#[cfg(test)]
mod unit_files_of_tests;
#[cfg(test)]
mod used_unit_files_tests;
#[cfg(test)]
mod yields_value_tests;
