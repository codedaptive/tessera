//! The template call scan: the fork's `vue-template-calls.ts`, the calls a Vue component's root `<template>`
//! makes, found with a quote-aware tag scanner and a small JavaScript lexer over the directive values and
//! interpolations. `ExprScan`'s methods (`expr_scan_word`, `expr_scan_punct`) each have a file.

mod directive;
mod directive_kind;
mod element_bindings;
mod expr_scan;
mod expr_scan_punct;
mod expr_scan_word;
mod ident_end;
mod identifiers;
mod is_ident_start;
mod js_keywords;
mod markup_frame;
mod mask_sfc;
mod open_paren;
mod open_tag;
mod parse_open_tag;
mod prev_token;
mod previous_non_ws;
mod root_template;
mod scan_expression;
mod scan_markup;
mod skip_regex;
mod skip_string;
mod skip_template_literal;
mod skip_ws;
mod tag_attr;
mod template_globals;
mod value_keywords;
mod void_elements;
mod vue_template_call;
mod vue_template_calls;

pub(crate) use directive::Directive;
pub(crate) use directive_kind::directive_kind;
pub(crate) use element_bindings::element_bindings;
pub(crate) use expr_scan::ExprScan;
pub(crate) use ident_end::ident_end;
pub(crate) use identifiers::identifiers;
pub(crate) use is_ident_start::is_ident_start;
pub(crate) use js_keywords::JS_KEYWORDS;
pub(crate) use markup_frame::MarkupFrame;
pub(crate) use mask_sfc::mask_sfc;
pub(crate) use open_paren::OpenParen;
pub(crate) use open_tag::OpenTag;
pub(crate) use parse_open_tag::parse_open_tag;
pub(crate) use prev_token::PrevToken;
pub(crate) use previous_non_ws::previous_non_ws;
pub(crate) use root_template::root_template;
pub(crate) use scan_expression::scan_expression;
pub(crate) use scan_markup::scan_markup;
pub(crate) use skip_regex::skip_regex;
pub(crate) use skip_string::skip_string;
pub(crate) use skip_template_literal::skip_template_literal;
pub(crate) use skip_ws::skip_ws;
pub(crate) use tag_attr::TagAttr;
pub(crate) use template_globals::TEMPLATE_GLOBALS;
pub(crate) use value_keywords::VALUE_KEYWORDS;
pub(crate) use void_elements::VOID_ELEMENTS;
pub(crate) use vue_template_call::VueTemplateCall;
pub(crate) use vue_template_calls::vue_template_calls;

#[cfg(test)]
mod directive_kind_tests;
#[cfg(test)]
mod directive_tests;
#[cfg(test)]
mod element_bindings_tests;
#[cfg(test)]
mod expr_scan_punct_tests;
#[cfg(test)]
mod expr_scan_tests;
#[cfg(test)]
mod expr_scan_word_tests;
#[cfg(test)]
mod ident_end_tests;
#[cfg(test)]
mod identifiers_tests;
#[cfg(test)]
mod is_ident_start_tests;
#[cfg(test)]
mod js_keywords_tests;
#[cfg(test)]
mod markup_frame_tests;
#[cfg(test)]
mod mask_sfc_tests;
#[cfg(test)]
mod open_paren_tests;
#[cfg(test)]
mod open_tag_tests;
#[cfg(test)]
mod parse_open_tag_tests;
#[cfg(test)]
mod prev_token_tests;
#[cfg(test)]
mod previous_non_ws_tests;
#[cfg(test)]
mod root_template_tests;
#[cfg(test)]
mod scan_expression_tests;
#[cfg(test)]
mod scan_markup_tests;
#[cfg(test)]
mod skip_regex_tests;
#[cfg(test)]
mod skip_string_tests;
#[cfg(test)]
mod skip_template_literal_tests;
#[cfg(test)]
mod skip_ws_tests;
#[cfg(test)]
mod tag_attr_tests;
#[cfg(test)]
mod template_globals_tests;
#[cfg(test)]
mod value_keywords_tests;
#[cfg(test)]
mod void_elements_tests;
#[cfg(test)]
mod vue_template_call_tests;
#[cfg(test)]
mod vue_template_calls_tests;
