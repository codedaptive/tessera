//! Rust receiver decisions, including source-written and extractor-retained chains.

mod args_end;
mod rust_field_declaration;
mod rust_lent_call;
pub(crate) use args_end::args_end;
pub(crate) use rust_field_declaration::rust_field_declaration;
pub(crate) use rust_lent_call::rust_lent_call;
mod match_rust_as_mut_chain_call;
mod match_rust_self_call;
mod match_rust_self_field_call;
mod match_rust_typed_receiver_call;
mod match_rust_written_receiver_call;
mod rust_chained_call_by_name;
mod rust_field_chain_at;
#[cfg(test)]
mod args_end_tests;
#[cfg(test)]
mod rust_field_declaration_tests;
#[cfg(test)]
mod rust_lent_call_tests;
mod rust_receiver_text;
mod rust_self_wrapper;
pub(crate) use match_rust_as_mut_chain_call::match_rust_as_mut_chain_call;
pub(crate) use match_rust_self_call::match_rust_self_call;
pub(crate) use match_rust_self_field_call::match_rust_self_field_call;
pub(crate) use match_rust_typed_receiver_call::match_rust_typed_receiver_call;
pub(crate) use match_rust_written_receiver_call::match_rust_written_receiver_call;
pub(crate) use rust_chained_call_by_name::rust_chained_call_by_name;
pub(crate) use rust_field_chain_at::rust_field_chain_at;
pub(crate) use rust_receiver_text::rust_receiver_text;
pub(crate) use rust_self_wrapper::rust_self_wrapper;
#[cfg(test)]
mod match_rust_as_mut_chain_call_tests;
#[cfg(test)]
mod match_rust_self_call_tests;
#[cfg(test)]
mod match_rust_self_field_call_tests;
#[cfg(test)]
mod match_rust_typed_receiver_call_tests;
#[cfg(test)]
mod match_rust_written_receiver_call_tests;
#[cfg(test)]
mod rust_chained_call_by_name_tests;
#[cfg(test)]
mod rust_field_chain_at_tests;
#[cfg(test)]
mod rust_receiver_text_tests;
#[cfg(test)]
mod rust_self_wrapper_tests;
