//! Type parameters are not project symbols (fork `src/resolution/type-parameters.ts`): a name an enclosing declaration
//! declares as a type parameter means that parameter, never a symbol elsewhere that shares it. The index does not
//! record type parameters, so they are read from the declaration heads around a reference.

mod collect_cpp_templates;
mod collect_go_receiver;
mod collect_head_brackets;
mod collect_parameters;
mod declaration_head;
mod declared_parameters;
mod declared_type_parameters;
mod enclosing_declarations;
mod file_lines;
mod gate_type_parameter;
mod is_closer;
mod is_opener;
mod leading_parameter_name;
mod matching_bracket;
mod name_index;
mod split_top_level;
mod trailing_identifier;
mod type_parameter_memo;
mod type_parameter_memo_clear;
mod type_parameters_in_scope;

pub use gate_type_parameter::gate_type_parameter;
pub use type_parameter_memo::TypeParameterMemo;
pub use type_parameters_in_scope::type_parameters_in_scope;

#[cfg(test)]
mod collect_cpp_templates_tests;
#[cfg(test)]
mod collect_go_receiver_tests;
#[cfg(test)]
mod collect_head_brackets_tests;
#[cfg(test)]
mod collect_parameters_tests;
#[cfg(test)]
mod declaration_head_tests;
#[cfg(test)]
mod declared_type_parameters_tests;
#[cfg(test)]
mod enclosing_declarations_tests;
#[cfg(test)]
mod file_lines_tests;
#[cfg(test)]
mod gate_type_parameter_tests;
#[cfg(test)]
mod is_closer_tests;
#[cfg(test)]
mod is_opener_tests;
#[cfg(test)]
mod leading_parameter_name_tests;
#[cfg(test)]
mod matching_bracket_tests;
#[cfg(test)]
mod name_index_tests;
#[cfg(test)]
mod split_top_level_tests;
#[cfg(test)]
mod trailing_identifier_tests;
#[cfg(test)]
mod type_parameter_memo_clear_tests;
#[cfg(test)]
mod type_parameters_in_scope_tests;
