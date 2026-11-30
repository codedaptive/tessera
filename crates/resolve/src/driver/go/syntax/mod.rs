//! Go source text read without the index: value chains, brackets, type spellings and signature results.

mod go_chain_link;
mod go_chain_link_kind;
mod go_chain_links;
mod go_closing_bracket;
mod go_header_value_end;
mod go_is_slice_index;
mod go_named_type;
mod go_normalize_type;
mod go_result_text;
mod go_split_top_level;
mod go_type_param_list;
mod go_type_text_end;
mod go_value_is_call;
mod is_go_type_literal;

pub(crate) use go_chain_link::GoChainLink;
pub(crate) use go_chain_link_kind::GoChainLinkKind;
pub(crate) use go_chain_links::go_chain_links;
pub(crate) use go_closing_bracket::go_closing_bracket;
pub(crate) use go_header_value_end::go_header_value_end;
pub(crate) use go_is_slice_index::go_is_slice_index;
pub(crate) use go_named_type::go_named_type;
pub(crate) use go_normalize_type::go_normalize_type;
pub(crate) use go_result_text::go_result_text;
pub(crate) use go_split_top_level::go_split_top_level;
pub(crate) use go_type_param_list::go_type_param_list;
pub(crate) use go_type_text_end::go_type_text_end;
pub(crate) use go_value_is_call::go_value_is_call;
pub(crate) use is_go_type_literal::is_go_type_literal;
use super::is_go_ident_byte;
use super::scope::{go_statement_end, go_window, is_go_type_keyword, GoDecl, GoDeclKind};

#[cfg(test)]
mod go_chain_links_tests;
#[cfg(test)]
mod go_closing_bracket_tests;
#[cfg(test)]
mod go_header_value_end_tests;
#[cfg(test)]
mod go_is_slice_index_tests;
#[cfg(test)]
mod go_named_type_tests;
#[cfg(test)]
mod go_normalize_type_tests;
#[cfg(test)]
mod go_result_text_tests;
#[cfg(test)]
mod go_split_top_level_tests;
#[cfg(test)]
mod go_type_param_list_tests;
#[cfg(test)]
mod go_type_text_end_tests;
#[cfg(test)]
mod go_value_is_call_tests;
#[cfg(test)]
mod is_go_type_literal_tests;
