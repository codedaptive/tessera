//! Go local scopes: which names a Go function's parameters and statements bind, and where.
// The resolver's Go gate reads this module; until it is wired, only the tests use it.
#![allow(dead_code)]

mod add_go_decl;
mod blank_go_code;
mod go_block_at;
mod go_capture;
mod go_closing;
mod go_decl;
mod go_decl_kind;
mod go_func_params;
mod go_header_blocks;
mod go_keywords;
mod go_local_decl;
mod go_param_names;
mod go_scope_index;
mod go_scopes;
mod go_scopes_clear;
mod go_scopes_index;
mod go_scopes_of;
mod go_short_decls;
mod go_signature;
mod go_statement_end;
mod go_var_decls;
mod go_var_spec;
mod go_window;
mod is_go_ident_byte;
mod is_go_type_keyword;
mod read_go_scopes;

pub(crate) use blank_go_code::blank_go_code;
pub(crate) use go_decl::GoDecl;
pub(crate) use go_decl_kind::GoDeclKind;
pub(crate) use go_local_decl::go_local_decl;
pub(crate) use go_scope_index::GoScopeIndex;
pub(crate) use go_scopes::GoScopes;
pub(crate) use read_go_scopes::read_go_scopes;
use add_go_decl::add_go_decl;
use go_block_at::go_block_at;
use go_capture::go_capture;
use go_closing::go_closing;
use go_func_params::go_func_params;
use go_header_blocks::go_header_blocks;
use go_keywords::go_keywords;
use go_param_names::go_param_names;
use go_scopes_of::go_scopes_of;
use go_short_decls::go_short_decls;
use go_signature::go_signature;
use go_statement_end::go_statement_end;
use go_var_decls::go_var_decls;
use go_var_spec::go_var_spec;
use go_window::go_window;
use is_go_ident_byte::is_go_ident_byte;
use is_go_type_keyword::is_go_type_keyword;

#[cfg(test)]
mod add_go_decl_tests;
#[cfg(test)]
mod blank_go_code_tests;
#[cfg(test)]
mod go_block_at_tests;
#[cfg(test)]
mod go_capture_tests;
#[cfg(test)]
mod go_closing_tests;
#[cfg(test)]
mod go_func_params_tests;
#[cfg(test)]
mod go_header_blocks_tests;
#[cfg(test)]
mod go_keywords_tests;
#[cfg(test)]
mod go_local_decl_tests;
#[cfg(test)]
mod go_param_names_tests;
#[cfg(test)]
mod go_scopes_clear_tests;
#[cfg(test)]
mod go_scopes_index_tests;
#[cfg(test)]
mod go_scopes_of_tests;
#[cfg(test)]
mod go_short_decls_tests;
#[cfg(test)]
mod go_signature_tests;
#[cfg(test)]
mod go_statement_end_tests;
#[cfg(test)]
mod go_var_decls_tests;
#[cfg(test)]
mod go_var_spec_tests;
#[cfg(test)]
mod go_window_tests;
#[cfg(test)]
mod is_go_ident_byte_tests;
#[cfg(test)]
mod is_go_type_keyword_tests;
#[cfg(test)]
mod read_go_scopes_tests;
