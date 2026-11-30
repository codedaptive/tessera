//! The text side of a Dart chain link's typed reading (fork `name-matcher.ts` at 4fdda779): each file's code with
//! comments and string contents blanked, and the chain read backwards from a link.

mod blank_dart_code;
mod dart_chain;
mod dart_chain_head;
mod dart_chain_link;
mod dart_chain_memo;
mod dart_code;
mod dart_code_of;
mod dart_extension_owner;
mod dart_group_close;
mod dart_group_open;
mod dart_name_start;
mod dart_name_uses;
mod dart_opening;
mod dart_prefixed_call_site;
mod dart_simple_type_name;
mod dart_type_arguments_end;
mod read_dart_chain;
#[cfg(test)]
use blank_dart_code::blank_dart_code;
pub(super) use dart_chain::DartChain;
pub(super) use dart_chain_head::DartChainHead;
pub(super) use dart_chain_link::DartChainLink;
pub(super) use dart_chain_memo::DartChainMemo;
#[cfg(test)]
use dart_code::DartCode;
pub(super) use dart_code_of::dart_code_of;
pub(super) use dart_extension_owner::DartExtensionOwner;
pub(super) use dart_group_close::dart_group_close;
pub(super) use dart_group_open::dart_group_open;
pub(super) use dart_name_start::dart_name_start;
pub(super) use dart_name_uses::dart_name_uses;
#[cfg(test)]
use dart_opening::dart_opening;
pub(super) use dart_prefixed_call_site::dart_prefixed_call_site;
pub(super) use dart_simple_type_name::dart_simple_type_name;
pub(super) use dart_type_arguments_end::dart_type_arguments_end;
pub(super) use read_dart_chain::read_dart_chain;

#[cfg(test)]
mod blank_dart_code_tests;
#[cfg(test)]
mod dart_code_of_tests;
#[cfg(test)]
mod dart_group_close_tests;
#[cfg(test)]
mod dart_group_open_tests;
#[cfg(test)]
mod dart_name_start_tests;
#[cfg(test)]
mod dart_name_uses_tests;
#[cfg(test)]
mod dart_opening_tests;
#[cfg(test)]
mod dart_prefixed_call_site_tests;
#[cfg(test)]
mod dart_simple_type_name_tests;
#[cfg(test)]
mod dart_type_arguments_end_tests;
#[cfg(test)]
mod read_dart_chain_tests;
