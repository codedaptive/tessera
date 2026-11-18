//! What a Dart chain evaluates to, link by link, and the member a later chain link calls (fork `name-matcher.ts` at
//! 4fdda779, `matchDartChainLink` and its typed reading).

mod dart_call_result;
mod dart_constant_type;
mod dart_expression_value;
mod dart_field_type;
mod dart_initializer_type;
mod dart_link_declared;
mod dart_local_type;
mod dart_non_type_words;
mod dart_owner_of;
mod dart_type_argument_lookups;
mod dart_value;
mod dart_variable_type;
mod match_dart_chain_link;
mod type_dart_chain;
mod type_dart_head;
mod type_dart_link;
mod type_dart_member_use;
mod type_dart_paren;
mod type_dart_prefixed_head;
pub(crate) use match_dart_chain_link::match_dart_chain_link;
#[cfg(test)]
use dart_call_result::dart_call_result;
#[cfg(test)]
use dart_constant_type::dart_constant_type;
#[cfg(test)]
use dart_expression_value::dart_expression_value;
#[cfg(test)]
use dart_field_type::dart_field_type;
#[cfg(test)]
use dart_initializer_type::dart_initializer_type;
#[cfg(test)]
use dart_link_declared::dart_link_declared;
#[cfg(test)]
use dart_local_type::dart_local_type;
#[cfg(test)]
use dart_owner_of::dart_owner_of;
#[cfg(test)]
use dart_value::DartValue;
#[cfg(test)]
use dart_variable_type::dart_variable_type;
#[cfg(test)]
use type_dart_chain::type_dart_chain;
#[cfg(test)]
use type_dart_head::type_dart_head;
#[cfg(test)]
use type_dart_link::type_dart_link;
#[cfg(test)]
use type_dart_member_use::type_dart_member_use;
#[cfg(test)]
use type_dart_paren::type_dart_paren;
#[cfg(test)]
use type_dart_prefixed_head::type_dart_prefixed_head;

#[cfg(test)]
mod dart_call_result_tests;
#[cfg(test)]
mod dart_constant_type_tests;
#[cfg(test)]
mod dart_expression_value_tests;
#[cfg(test)]
mod dart_field_type_tests;
#[cfg(test)]
mod dart_initializer_type_tests;
#[cfg(test)]
mod dart_link_declared_tests;
#[cfg(test)]
mod dart_local_type_tests;
#[cfg(test)]
mod dart_owner_of_tests;
#[cfg(test)]
mod dart_variable_type_tests;
#[cfg(test)]
mod match_dart_chain_link_tests;
#[cfg(test)]
mod type_dart_chain_tests;
#[cfg(test)]
mod type_dart_head_tests;
#[cfg(test)]
mod type_dart_link_tests;
#[cfg(test)]
mod type_dart_member_use_tests;
#[cfg(test)]
mod type_dart_paren_tests;
#[cfg(test)]
mod type_dart_prefixed_head_tests;
