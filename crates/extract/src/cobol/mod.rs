//! The COBOL extractor (the fork's `src/extraction/languages/cobol.ts`) on the shared native tree-sitter walker.

mod call_refs;
mod cobol_extractor;
mod cobol_hooks;
mod cobol_language;
mod cobol_pre_parse;
mod cobol_ref;
mod collapse;
mod collect_refs;
mod current_scope;
mod data_item;
mod deref_same_file_value;
mod emit_write_refs;
mod end_line_of;
mod group_end;
mod handle_copy;
mod handle_exec;
mod header_name;
mod is_js_space_char;
mod is_top_level;
mod js_trimmed;
mod js_view_of;
mod named_children;
mod program_name;
mod read_data_items;
mod strip_quotes;
mod terminate_sql_includes;
mod walk_data_entries;
mod walk_procedure_children;
use call_refs::call_refs;
pub use cobol_extractor::CobolExtractor;
use cobol_pre_parse::cobol_pre_parse;
use cobol_ref::cobol_ref;
use collapse::collapse;
use collect_refs::collect_refs;
use current_scope::current_scope;
use data_item::DataItem;
use deref_same_file_value::deref_same_file_value;
use emit_write_refs::emit_write_refs;
use end_line_of::end_line_of;
use group_end::group_end;
use handle_copy::handle_copy;
use handle_exec::handle_exec;
use header_name::header_name;
use is_js_space_char::is_js_space_char;
use is_top_level::is_top_level;
use js_trimmed::js_trimmed;
use js_view_of::js_view_of;
use named_children::named_children;
use program_name::program_name;
use read_data_items::read_data_items;
use strip_quotes::strip_quotes;
use terminate_sql_includes::terminate_sql_includes;
use walk_data_entries::walk_data_entries;
use walk_procedure_children::walk_procedure_children;
#[cfg(test)]
mod call_refs_tests;
#[cfg(test)]
mod cobol_hooks_tests;
#[cfg(test)]
mod cobol_language_tests;
#[cfg(test)]
mod cobol_pre_parse_tests;
#[cfg(test)]
mod cobol_ref_tests;
#[cfg(test)]
mod collapse_tests;
#[cfg(test)]
mod collect_refs_tests;
#[cfg(test)]
mod current_scope_tests;
#[cfg(test)]
mod deref_same_file_value_tests;
#[cfg(test)]
mod emit_write_refs_tests;
#[cfg(test)]
mod end_line_of_tests;
#[cfg(test)]
mod group_end_tests;
#[cfg(test)]
mod handle_copy_tests;
#[cfg(test)]
mod handle_exec_tests;
#[cfg(test)]
mod header_name_tests;
#[cfg(test)]
mod is_js_space_char_tests;
#[cfg(test)]
mod is_top_level_tests;
#[cfg(test)]
mod js_trimmed_tests;
#[cfg(test)]
mod js_view_of_tests;
#[cfg(test)]
mod named_children_tests;
#[cfg(test)]
mod program_name_tests;
#[cfg(test)]
mod read_data_items_tests;
#[cfg(test)]
mod strip_quotes_tests;
#[cfg(test)]
mod terminate_sql_includes_tests;
#[cfg(test)]
mod test_support;
#[cfg(test)]
mod walk_data_entries_tests;
#[cfg(test)]
mod walk_procedure_children_tests;
