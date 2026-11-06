//! Erlang form and call hooks for the shared native tree-sitter walker.

mod atom_text;
mod collapsed_text;
mod erlang_call;
mod erlang_extractor;
mod erlang_fun_reference;
mod erlang_hooks;
mod erlang_import;
mod erlang_language;
mod erlang_mfa_call;
mod erlang_server_call;
mod erlang_state;
mod erlang_static_call;
mod handle_app_resource;
mod handle_behaviour;
mod handle_fun_decl;
mod handle_pp_define;
mod handle_record_decl;
mod handle_type_alias;
mod named_arg_count;
mod preceding_spec;
mod read_module_facts;

use atom_text::atom_text;
use collapsed_text::collapsed_text;
use erlang_call::erlang_call;
pub(crate) use erlang_extractor::ErlangExtractor;
use erlang_fun_reference::erlang_fun_reference;
use erlang_import::erlang_import;
use erlang_mfa_call::erlang_mfa_call;
use erlang_server_call::erlang_server_call;
use erlang_state::ErlangState;
use erlang_static_call::erlang_static_call;
use handle_app_resource::handle_app_resource;
use handle_behaviour::handle_behaviour;
use handle_fun_decl::handle_fun_decl;
use handle_pp_define::handle_pp_define;
use handle_record_decl::handle_record_decl;
use handle_type_alias::handle_type_alias;
use named_arg_count::named_arg_count;
use preceding_spec::preceding_spec;
use read_module_facts::read_module_facts;

#[cfg(test)]
mod atom_text_tests;
#[cfg(test)]
mod collapsed_text_tests;
#[cfg(test)]
mod erlang_call_tests;
#[cfg(test)]
mod erlang_fun_reference_tests;
#[cfg(test)]
mod erlang_hooks_tests;
#[cfg(test)]
mod erlang_import_tests;
#[cfg(test)]
mod erlang_language_tests;
#[cfg(test)]
mod erlang_mfa_call_tests;
#[cfg(test)]
mod erlang_server_call_tests;
#[cfg(test)]
mod erlang_static_call_tests;
#[cfg(test)]
mod handle_app_resource_tests;
#[cfg(test)]
mod handle_behaviour_tests;
#[cfg(test)]
mod handle_fun_decl_tests;
#[cfg(test)]
mod handle_pp_define_tests;
#[cfg(test)]
mod handle_record_decl_tests;
#[cfg(test)]
mod handle_type_alias_tests;
#[cfg(test)]
mod named_arg_count_tests;
#[cfg(test)]
mod preceding_spec_tests;
#[cfg(test)]
mod read_module_facts_tests;
#[cfg(test)]
mod test_support;
