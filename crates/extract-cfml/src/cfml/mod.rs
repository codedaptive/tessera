//! CFML files (`.cfc`, `.cfm`, `.cfs`): the fork's `CfmlExtractor` (`src/extraction/cfml-extractor.ts`), its
//! methods one per file.

mod add_block_errors;
mod add_tag_expression;
mod adopt_tag_expression_refs;
mod cf_start_tag;
mod cf_tag_name;
mod cfml_extractor;
mod cfml_grammar;
mod component_name_from_path;
mod create_file_node;
mod delegate_nested_tags;
mod delegate_query_tag;
mod delegate_script_tag;
mod extract_bare_script;
mod extract_cfml;
mod extract_component;
mod extract_function_tag;
mod extract_include_tag;
mod extract_interface_tag;
mod extract_tag_based;
mod extract_tag_expressions;
mod file_ref;
mod fold_bare_script;
mod is_bare_script_cfml;
mod merge_query_refs;
mod merge_script_result;
mod position;
mod push_inheritance_refs;
mod self_close_tag_name;
mod tag_attr;
mod tag_attr_value_node;
mod tag_expression;
mod tag_expression_at;
mod tag_expression_source;
mod tag_node;
mod visit_cf_tag;
mod visit_tag;
mod walk_program;
use cfml_extractor::CfmlExtractor;
use cfml_grammar::cfml_grammar;
pub use extract_cfml::extract_cfml;
pub use is_bare_script_cfml::is_bare_script_cfml;
use tag_expression::TagExpression;
use tag_expression_at::tag_expression_at;
#[cfg(test)]
mod add_block_errors_tests;
#[cfg(test)]
mod add_tag_expression_tests;
#[cfg(test)]
mod adopt_tag_expression_refs_tests;
#[cfg(test)]
mod cf_start_tag_tests;
#[cfg(test)]
mod cf_tag_name_tests;
#[cfg(test)]
mod cfml_extractor_tests;
#[cfg(test)]
mod cfml_grammar_tests;
#[cfg(test)]
mod component_name_from_path_tests;
#[cfg(test)]
mod create_file_node_tests;
#[cfg(test)]
mod delegate_nested_tags_tests;
#[cfg(test)]
mod delegate_query_tag_tests;
#[cfg(test)]
mod delegate_script_tag_tests;
#[cfg(test)]
mod extract_bare_script_tests;
#[cfg(test)]
mod extract_cfml_tests;
#[cfg(test)]
mod extract_component_tests;
#[cfg(test)]
mod extract_function_tag_tests;
#[cfg(test)]
mod extract_include_tag_tests;
#[cfg(test)]
mod extract_interface_tag_tests;
#[cfg(test)]
mod extract_tag_based_tests;
#[cfg(test)]
mod extract_tag_expressions_tests;
#[cfg(test)]
mod file_ref_tests;
#[cfg(test)]
mod fold_bare_script_tests;
#[cfg(test)]
mod is_bare_script_cfml_tests;
#[cfg(test)]
mod merge_query_refs_tests;
#[cfg(test)]
mod merge_script_result_tests;
#[cfg(test)]
mod position_tests;
#[cfg(test)]
mod push_inheritance_refs_tests;
#[cfg(test)]
mod self_close_tag_name_tests;
#[cfg(test)]
mod tag_attr_tests;
#[cfg(test)]
mod tag_attr_value_node_tests;
#[cfg(test)]
mod tag_expression_at_tests;
#[cfg(test)]
mod tag_expression_source_tests;
#[cfg(test)]
mod tag_node_tests;
#[cfg(test)]
mod test_support;
#[cfg(test)]
mod visit_cf_tag_tests;
#[cfg(test)]
mod visit_tag_tests;
#[cfg(test)]
mod walk_program_tests;
