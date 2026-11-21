//! Calls written inside Rust macro bodies, which the kernel leaves as raw token trees.

mod append_rust_macro_calls;
mod bracket_depth;
mod call_receiver;
mod closure_parameters;
mod extend_receiver;
mod find_macro_bodies;
mod fn_parameters;
mod group_rust_tokens;
mod is_attribute_at;
mod is_fn_trait_name;
mod is_path_segment;
mod keyword_at;
mod lex_rust_tokens;
mod macro_call;
mod macro_call_name;
mod macro_invocation_at;
mod mark_shadowed_matches;
mod opens_generic;
mod path_keywords;
mod pattern_regions;
mod quoted_literal_end;
mod read_call_chain;
mod read_chain_root;
mod read_enum;
mod read_macro_calls;
mod read_rust_macro_calls;
mod rust_token;
mod skip_generic;
mod token_in;
mod token_is;
mod token_kind;
mod type_start;
mod unclosed_angle;
pub(crate) use append_rust_macro_calls::append_rust_macro_calls;
use bracket_depth::bracket_depth;
use call_receiver::CallReceiver;
use closure_parameters::closure_parameters;
use extend_receiver::extend_receiver;
use find_macro_bodies::find_macro_bodies;
use fn_parameters::fn_parameters;
use group_rust_tokens::group_rust_tokens;
use is_attribute_at::is_attribute_at;
use is_fn_trait_name::is_fn_trait_name;
use is_path_segment::is_path_segment;
use keyword_at::keyword_at;
use lex_rust_tokens::lex_rust_tokens;
pub(crate) use macro_call::MacroCall;
use macro_call_name::macro_call_name;
use macro_invocation_at::macro_invocation_at;
use mark_shadowed_matches::mark_shadowed_matches;
use opens_generic::opens_generic;
use path_keywords::PATH_KEYWORDS;
use pattern_regions::pattern_regions;
use quoted_literal_end::quoted_literal_end;
use read_call_chain::read_call_chain;
use read_chain_root::read_chain_root;
use read_enum::read_enum;
use read_macro_calls::read_macro_calls;
pub(crate) use read_rust_macro_calls::read_rust_macro_calls;
use rust_token::RustToken;
use skip_generic::skip_generic;
use token_in::token_in;
use token_is::token_is;
use token_kind::TokenKind;
use type_start::type_start;
use unclosed_angle::unclosed_angle;
#[cfg(test)]
mod append_rust_macro_calls_tests;
#[cfg(test)]
mod bracket_depth_tests;
#[cfg(test)]
mod extend_receiver_tests;
#[cfg(test)]
mod find_macro_bodies_tests;
#[cfg(test)]
mod group_rust_tokens_tests;
#[cfg(test)]
mod is_attribute_at_tests;
#[cfg(test)]
mod is_fn_trait_name_tests;
#[cfg(test)]
mod is_path_segment_tests;
#[cfg(test)]
mod lex_rust_tokens_tests;
#[cfg(test)]
mod macro_call_name_tests;
#[cfg(test)]
mod macro_invocation_at_tests;
#[cfg(test)]
mod mark_shadowed_matches_tests;
#[cfg(test)]
mod opens_generic_tests;
#[cfg(test)]
mod pattern_regions_tests;
#[cfg(test)]
mod quoted_literal_end_tests;
#[cfg(test)]
mod read_call_chain_tests;
#[cfg(test)]
mod read_chain_root_tests;
#[cfg(test)]
mod read_enum_tests;
#[cfg(test)]
mod read_macro_calls_tests;
#[cfg(test)]
mod read_rust_macro_calls_lexer_tests;
#[cfg(test)]
mod read_rust_macro_calls_oracle_tests;
#[cfg(test)]
mod read_rust_macro_calls_tests;
#[cfg(test)]
mod skip_generic_tests;
#[cfg(test)]
mod token_is_tests;
#[cfg(test)]
mod unclosed_angle_tests;
