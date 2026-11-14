//! `scan_declaration`: the declaration branches of the fork's `preParsePascal` scan (pascal-preparse.ts:1023-1049).

use std::collections::HashMap;

use super::blank_conditionals_after_header::{blank_conditionals_after_header, MAX_HEADER_PART_LENGTH};
use super::chars::LPAREN;
use super::class_before::class_before;
use super::conditional_group::ConditionalGroup;
use super::is_routine_keyword::is_routine_keyword;
use super::lower_slice::lower_slice;
use super::routine_name_end::routine_name_end;
use super::scan_anonymous_record::scan_anonymous_record;
use super::scan_for_in_variable::scan_for_in_variable;
use super::scan_parameter_list::scan_parameter_list;
use super::scan_property_override::scan_property_override;
use super::semicolon_end::semicolon_end;
use super::skip_trivia::skip_trivia;
use super::unit_at::unit_at;

/// At the word from `i` to `e`, read a routine header (its parameters' attributes, then the conditionals after it),
/// a property override, an anonymous record or a for-in variable, pushing what to blank onto `ranges` and `words`.
/// Returns the index to resume scanning from, or `None` when the word starts none of these.
pub(crate) fn scan_declaration(
    s: &[u16],
    i: usize,
    e: usize,
    group_at: &HashMap<usize, &ConditionalGroup>,
    ranges: &mut Vec<(usize, usize)>,
    words: &mut Vec<(usize, usize, &'static str)>,
) -> Option<usize> {
    let len = e - i;
    // The keywords read here are 6 to 11 units long, `for` aside.
    let word = if (6..=11).contains(&len) { lower_slice(s, i, e) } else { String::new() };
    // `operator` is no reserved word in Delphi (a call `Operator([1, 2])` is code), so it starts a header only after
    // `class`.
    if is_routine_keyword(&word) && (word != "operator" || class_before(s, i).is_some()) {
        let open = skip_trivia(s, routine_name_end(s, e));
        let next = if unit_at(s, open) == LPAREN { scan_parameter_list(s, open, ranges) } else { e };
        if !group_at.is_empty() {
            if let Some(header_end) = semicolon_end(s, next, MAX_HEADER_PART_LENGTH) {
                blank_conditionals_after_header(s, header_end, group_at, ranges);
            }
        }
        return Some(next);
    }
    match word.as_str() {
        "property" => Some(scan_property_override(s, i, e, ranges)),
        "record" => Some(scan_anonymous_record(s, i, e, ranges, words)),
        _ if len == 3 && lower_slice(s, i, e) == "for" => Some(scan_for_in_variable(s, e, ranges)),
        _ => None,
    }
}
