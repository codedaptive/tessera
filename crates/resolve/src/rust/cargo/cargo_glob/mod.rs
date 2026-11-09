//! Cargo workspace glob matching follows picomatch 4.0.7's dot:false tokenizer and its non-unicode JS regex output.
//! UTF-16 expressions are deferred into an arena and evaluated with explicit backtracking/capture continuations.
//! Only the UTF-16 length limit and inputs for which picomatch throws return errors; invalid regex output never matches
//! except through picomatch's exact-string shortcut. This module does not provide picomatch's other option surfaces.

mod glob_class;
mod glob_group_prefix;
mod glob_group_prefix_new;
mod parse_glob_class_unit;
mod read_glob_class;
use glob_class::GlobClass;
use glob_group_prefix::GlobGroupPrefix;
use parse_glob_class_unit::parse_glob_class_unit;
use read_glob_class::read_glob_class;
mod expand_glob_range;
#[cfg(test)]
mod glob_class_tests;
#[cfg(test)]
mod glob_group_prefix_new_tests;
#[cfg(test)]
mod glob_group_prefix_tests;
mod glob_parse;
mod glob_vm;
mod legacy_glob_octal;
#[cfg(test)]
mod parse_glob_class_unit_tests;
mod parse_glob_segment;
#[cfg(test)]
mod read_glob_class_tests;
mod regex_glob_class;
use expand_glob_range::expand_glob_range;
use glob_parse::defer_glob;
use glob_parse::GlobParse;
use legacy_glob_octal::legacy_glob_octal;
use parse_glob_segment::parse_glob_segment;
use regex_glob_class::regex_glob_class;
mod balanced_end;
mod cargo_glob;
mod cargo_glob_error;
mod cargo_glob_is_match;
mod cargo_glob_new;
mod evaluate_glob;
mod evaluate_glob_assertion;
mod evaluate_glob_leaf;
#[cfg(test)]
mod expand_glob_range_tests;
mod fast_glob;
#[cfg(test)]
mod legacy_glob_octal_tests;
#[cfg(test)]
mod parse_glob_segment_tests;
#[cfg(test)]
mod regex_glob_class_tests;
mod token_fastpath;
use evaluate_glob_assertion::evaluate_glob_assertion;
use evaluate_glob_leaf::evaluate_glob_leaf;
#[cfg(test)]
mod evaluate_glob_assertion_tests;
#[cfg(test)]
mod evaluate_glob_leaf_tests;
use fast_glob::fast_glob;
use token_fastpath::token_fastpath;
#[cfg(test)]
mod fast_glob_tests;
mod glob_node;
mod glob_state;
mod parse_glob;
mod parse_glob_atom;
mod parse_glob_brace;
mod parse_glob_class;
mod parse_glob_escape;
mod parse_glob_group;
mod parse_glob_star;
mod posix_ranges;
mod repeat_glob;
mod rewrite_repeated_extglob;
mod split_glob;
#[cfg(test)]
mod token_fastpath_tests;
mod validate_glob;

use balanced_end::balanced_end;
pub(crate) use cargo_glob::CargoGlob;
pub(crate) use cargo_glob_error::CargoGlobError;
use evaluate_glob::evaluate_glob;
use glob_node::GlobNode;
use glob_state::GlobState;
use parse_glob::parse_glob;
use parse_glob_atom::parse_glob_atom;
use parse_glob_brace::parse_glob_brace;
use parse_glob_class::parse_glob_class;
use parse_glob_escape::parse_glob_escape;
use parse_glob_group::parse_glob_group;
use parse_glob_star::parse_glob_star;
use posix_ranges::posix_ranges;
use repeat_glob::repeat_glob;
use rewrite_repeated_extglob::rewrite_repeated_extglob;
use split_glob::split_glob;
use validate_glob::validate_glob;

#[cfg(test)]
mod balanced_end_tests;
#[cfg(test)]
mod cargo_glob_error_tests;
#[cfg(test)]
mod cargo_glob_is_match_tests;
#[cfg(test)]
mod cargo_glob_new_tests;
#[cfg(test)]
mod cargo_glob_tests;
#[cfg(test)]
mod evaluate_glob_tests;
#[cfg(test)]
mod glob_node_tests;
#[cfg(test)]
mod glob_state_tests;
#[cfg(test)]
mod parse_glob_atom_tests;
#[cfg(test)]
mod parse_glob_brace_tests;
#[cfg(test)]
mod parse_glob_class_tests;
#[cfg(test)]
mod parse_glob_escape_tests;
#[cfg(test)]
mod parse_glob_group_tests;
#[cfg(test)]
mod parse_glob_star_tests;
#[cfg(test)]
mod parse_glob_tests;
#[cfg(test)]
mod posix_ranges_tests;
#[cfg(test)]
mod repeat_glob_tests;
#[cfg(test)]
mod rewrite_repeated_extglob_tests;
#[cfg(test)]
mod split_glob_tests;
#[cfg(test)]
mod validate_glob_tests;
