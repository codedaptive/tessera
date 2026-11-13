//! Erlang's arity-carrying references: `f/N` and `mod::f/N` against functions whose qualified name is `mod::f/N`.

mod erlang_arity_name;
mod erlang_existence_name;
mod erlang_imported_module;
mod is_erlang_arity;
mod match_erlang_arity;
mod match_erlang_qualified;
pub(crate) use erlang_arity_name::erlang_arity_name;
pub(crate) use erlang_existence_name::erlang_existence_name;
pub(crate) use match_erlang_arity::match_erlang_arity;
pub(crate) use match_erlang_qualified::match_erlang_qualified;
#[cfg(test)]
mod erlang_arity_name_tests;
#[cfg(test)]
mod erlang_existence_name_tests;
#[cfg(test)]
mod erlang_imported_module_tests;
#[cfg(test)]
mod is_erlang_arity_tests;
#[cfg(test)]
mod match_erlang_arity_tests;
#[cfg(test)]
mod match_erlang_qualified_tests;
