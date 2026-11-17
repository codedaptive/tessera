//! Dart's local scopes (fork `dart-local-scope.ts` at 4fdda779): a name a Dart function, closure or block around a
//! call declares, a parameter, a local, a loop or `catch` variable, a pattern variable, is what a bare call of that
//! name means there (`gate_dart_local`). Each file's bindings are read once from its source, its literals, comments
//! and type arguments blanked, and kept in `DartMemo`. Offsets are bytes of the source.

mod bind_locals;
mod bind_parameters;
mod blank_dart_literals;
mod blank_type_arguments;
mod block_end;
mod brackets;
mod dart_file_scopes;
mod dart_keywords;
mod dart_reserved;
mod destructurings;
mod enclosing_block;
mod end_of_constructor;
mod end_of_statement;
mod file_scopes;
mod first_from;
mod for_head_names;
mod free_words;
mod gate_dart_local;
mod index_at;
mod innermost;
mod is_call_arguments;
mod is_constructor_head;
mod is_dart_locally_bound;
mod is_declaration_type;
mod is_ident_start;
mod is_js_space;
mod is_space;
mod is_type_body;
mod is_word_char;
mod lexer;
mod lexer_blank;
mod lexer_in_code;
mod lexer_in_string;
mod lexer_interpolation_brace;
mod match_brackets;
mod name_column;
mod parameter_names;
mod pattern_binders;
mod pattern_variables;
mod read_scopes;
mod scope;
mod skip_space;
mod split_parameters;
mod starts_free;
mod token;
mod token_before;
mod trim_space;
mod type_arguments_end;
pub(super) use dart_file_scopes::DartFileScopes;
pub(crate) use gate_dart_local::gate_dart_local;
pub(super) use is_dart_locally_bound::is_dart_locally_bound;
pub(in crate::name_match::dart_scope) use is_word_char::is_word_char;
#[cfg(test)]
mod bind_locals_tests;
#[cfg(test)]
mod bind_parameters_tests;
#[cfg(test)]
mod blank_dart_literals_tests;
#[cfg(test)]
mod blank_type_arguments_tests;
#[cfg(test)]
mod block_end_tests;
#[cfg(test)]
mod brackets_tests;
#[cfg(test)]
mod dart_keywords_tests;
#[cfg(test)]
mod dart_reserved_tests;
#[cfg(test)]
mod destructurings_tests;
#[cfg(test)]
mod enclosing_block_tests;
#[cfg(test)]
mod end_of_constructor_tests;
#[cfg(test)]
mod end_of_statement_tests;
#[cfg(test)]
mod file_scopes_tests;
#[cfg(test)]
mod first_from_tests;
#[cfg(test)]
mod for_head_names_tests;
#[cfg(test)]
mod free_words_tests;
#[cfg(test)]
mod gate_dart_local_tests;
#[cfg(test)]
mod index_at_tests;
#[cfg(test)]
mod innermost_tests;
#[cfg(test)]
mod is_call_arguments_tests;
#[cfg(test)]
mod is_constructor_head_tests;
#[cfg(test)]
mod is_declaration_type_tests;
#[cfg(test)]
mod is_ident_start_tests;
#[cfg(test)]
mod is_js_space_tests;
#[cfg(test)]
mod is_space_tests;
#[cfg(test)]
mod is_type_body_tests;
#[cfg(test)]
mod is_word_char_tests;
#[cfg(test)]
mod lexer_blank_tests;
#[cfg(test)]
mod lexer_in_code_tests;
#[cfg(test)]
mod lexer_in_string_tests;
#[cfg(test)]
mod lexer_interpolation_brace_tests;
#[cfg(test)]
mod match_brackets_tests;
#[cfg(test)]
mod name_column_tests;
#[cfg(test)]
mod parameter_names_tests;
#[cfg(test)]
mod pattern_binders_tests;
#[cfg(test)]
mod pattern_variables_tests;
#[cfg(test)]
mod read_scopes_tests;
#[cfg(test)]
mod skip_space_tests;
#[cfg(test)]
mod split_parameters_tests;
#[cfg(test)]
mod starts_free_tests;
#[cfg(test)]
mod token_before_tests;
#[cfg(test)]
mod trim_space_tests;
#[cfg(test)]
mod type_arguments_end_tests;
#[cfg(test)]
mod is_dart_locally_bound_tests;
