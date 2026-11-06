//! Query-time dynamic dispatch detection; no graph mutation or persistence.

mod boundary_comment_lang;
use boundary_comment_lang::boundary_comment_lang;
mod boundary_form;
use boundary_form::BoundaryForm;
mod boundary_forms;
use boundary_forms::BOUNDARY_FORMS;
mod boundary_match;
pub use boundary_match::BoundaryMatch;
mod boundary_snippet;
use boundary_snippet::boundary_snippet;
mod derive_boundary_key;
use derive_boundary_key::derive_boundary_key;
mod is_runtime_import_argument;
use is_runtime_import_argument::is_runtime_import_argument;
mod match_balanced_paren;
use match_balanced_paren::match_balanced_paren;
mod max_matches_per_body;
use max_matches_per_body::MAX_MATCHES_PER_BODY;
mod record_boundary;
use record_boundary::record_boundary;
mod scan_dynamic_dispatch;
pub use scan_dynamic_dispatch::scan_dynamic_dispatch;
mod scan_python_getattr;
use scan_python_getattr::scan_python_getattr;
mod single_string_literal;
use single_string_literal::single_string_literal;
#[cfg(test)]
mod boundary_comment_lang_tests;
#[cfg(test)]
mod boundary_snippet_tests;
#[cfg(test)]
mod derive_boundary_key_tests;
#[cfg(test)]
mod is_runtime_import_argument_tests;
#[cfg(test)]
mod match_balanced_paren_tests;
#[cfg(test)]
mod record_boundary_tests;
#[cfg(test)]
mod scan_dynamic_dispatch_tests;
#[cfg(test)]
mod scan_python_getattr_tests;
#[cfg(test)]
mod single_string_literal_tests;
