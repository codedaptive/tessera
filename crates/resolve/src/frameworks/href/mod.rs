//! Reading a navigation destination out of source text: string and template literals, conditionals, a call's
//! arguments and a local's initializer (fork frameworks/expo-router.ts:166-530), shared by the SvelteKit and Vue
//! Router resolvers and the SvelteKit link synthesizer.

mod balanced;
mod hole;
mod href_arms;
mod href_literal;
mod index_at_depth0;
mod local_search_start;
mod match_paren;
mod max_call_lines;
mod nth_argument_text;
mod parse_href_expression;
mod read_href_via_local;
mod read_string_at;
mod skip_template;
mod strip_cast_tail;
mod to_href;
pub(crate) use hole::HOLE;
pub(crate) use href_arms::href_arms;
pub(crate) use href_literal::HrefLiteral;
pub(crate) use local_search_start::local_search_start;
pub(crate) use nth_argument_text::nth_argument_text;
pub(crate) use parse_href_expression::parse_href_expression;
pub(crate) use read_href_via_local::read_href_via_local;
pub(crate) use read_string_at::read_string_at;
pub(crate) use to_href::to_href;
#[cfg(test)]
mod balanced_tests;
#[cfg(test)]
mod hole_tests;
#[cfg(test)]
mod href_arms_tests;
#[cfg(test)]
mod index_at_depth0_tests;
#[cfg(test)]
mod local_search_start_tests;
#[cfg(test)]
mod match_paren_tests;
#[cfg(test)]
mod max_call_lines_tests;
#[cfg(test)]
mod nth_argument_text_tests;
#[cfg(test)]
mod parse_href_expression_tests;
#[cfg(test)]
mod read_href_via_local_tests;
#[cfg(test)]
mod read_string_at_tests;
#[cfg(test)]
mod skip_template_tests;
#[cfg(test)]
mod strip_cast_tail_tests;
#[cfg(test)]
mod to_href_tests;
