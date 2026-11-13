//! Pascal's pre-parse: blanks Delphi syntax the grammar has no rule for, offsets kept. A port of the fork's
//! `src/extraction/languages/pascal-preparse.ts`, scanning the source as UTF-16 code units so every offset is the one
//! JavaScript computes.

mod anonymous_record_decl_start;
mod apply_edits;
mod blank_conditionals_after_header;
mod blank_duplicate_begins;
mod chars;
mod class_before;
mod comment_or_string_end;
mod conditional_group;
mod conditional_groups;
mod ends_statement;
mod first_word;
mod holds_block;
mod holds_body;
mod index_of;
mod is_comment_start;
mod is_ident_part;
mod is_ident_start;
mod is_routine_keyword;
mod is_space;
mod last_index_of;
mod lower_slice;
mod lower_word_at;
mod may_need_fixes;
mod not_in_record_fields;
mod open_blocks;
mod pre_parse_pascal;
mod record_end;
mod routine_name_end;
mod scan_anonymous_record;
mod scan_declaration;
mod scan_for_in_variable;
mod scan_parameter_list;
mod scan_property_override;
mod scan_source;
mod semicolon_end;
mod shape;
mod skip_trivia;
mod statement_position;
mod statements_shape;
mod token_end_before;
mod unit_at;
mod word_end;
mod word_start_before;
mod wrap_alternative_statements;

pub use pre_parse_pascal::pre_parse_pascal;

#[cfg(test)]
mod anonymous_record_decl_start_tests;
#[cfg(test)]
mod apply_edits_tests;
#[cfg(test)]
mod blank_conditionals_after_header_tests;
#[cfg(test)]
mod blank_duplicate_begins_tests;
#[cfg(test)]
mod class_before_tests;
#[cfg(test)]
mod comment_or_string_end_tests;
#[cfg(test)]
mod conditional_groups_tests;
#[cfg(test)]
mod ends_statement_tests;
#[cfg(test)]
mod first_word_tests;
#[cfg(test)]
mod holds_block_tests;
#[cfg(test)]
mod holds_body_tests;
#[cfg(test)]
mod index_of_tests;
#[cfg(test)]
mod is_comment_start_tests;
#[cfg(test)]
mod is_ident_part_tests;
#[cfg(test)]
mod is_ident_start_tests;
#[cfg(test)]
mod is_routine_keyword_tests;
#[cfg(test)]
mod is_space_tests;
#[cfg(test)]
mod last_index_of_tests;
#[cfg(test)]
mod lower_slice_tests;
#[cfg(test)]
mod lower_word_at_tests;
#[cfg(test)]
mod may_need_fixes_tests;
#[cfg(test)]
mod not_in_record_fields_tests;
#[cfg(test)]
mod open_blocks_tests;
#[cfg(test)]
mod pre_parse_pascal_boundary_tests;
#[cfg(test)]
mod pre_parse_pascal_tests;
#[cfg(test)]
mod record_end_tests;
#[cfg(test)]
mod routine_name_end_tests;
#[cfg(test)]
mod scan_anonymous_record_tests;
#[cfg(test)]
mod scan_declaration_tests;
#[cfg(test)]
mod scan_for_in_variable_tests;
#[cfg(test)]
mod scan_parameter_list_tests;
#[cfg(test)]
mod scan_property_override_tests;
#[cfg(test)]
mod scan_source_tests;
#[cfg(test)]
mod semicolon_end_tests;
#[cfg(test)]
mod skip_trivia_tests;
#[cfg(test)]
mod statement_position_tests;
#[cfg(test)]
mod statements_shape_tests;
#[cfg(test)]
mod token_end_before_tests;
#[cfg(test)]
mod unit_at_tests;
#[cfg(test)]
mod word_end_tests;
#[cfg(test)]
mod word_start_before_tests;
#[cfg(test)]
mod wrap_alternative_statements_tests;
