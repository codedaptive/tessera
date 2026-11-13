//! `pre_parse_pascal`: the fork's `preParsePascal` (pascal-preparse.ts:993-1083), the Pascal extractor's pre-parse.
//!
//! Offset-preserving source fixes the Pascal grammar needs before it parses a Delphi unit. Each one blanks syntax the
//! grammar has no rule for with spaces, or writes a word it knows in its place, keeping every line break, so node
//! positions and text stay where they are (pascal-preparse.ts:1-60 lists them): attributes on routine parameters,
//! the inline variable of a `for … in` loop, property overrides, conditionals right after a routine's header,
//! duplicate `begin`s across a conditional's branches, anonymous record types, re-raises, labels that end their block,
//! and alternative statements where the grammar takes one.

use std::collections::HashMap;

use super::apply_edits::apply_edits;
use super::blank_duplicate_begins::blank_duplicate_begins;
use super::chars::{DOLLAR, LBRACE};
use super::conditional_group::ConditionalGroup;
use super::conditional_groups::conditional_groups;
use super::may_need_fixes::may_need_fixes;
use super::scan_source::scan_source;
use super::wrap_alternative_statements::wrap_alternative_statements;

/// The source the Pascal grammar parses: `source` with what the grammar can't parse blanked, every offset and length
/// the same in UTF-16 units as the fork computes them (a blanked unit of a surrogate pair is a space of its own).
/// Returns the source unchanged when there is nothing to blank.
pub fn pre_parse_pascal(source: &str) -> String {
    let s: Vec<u16> = source.encode_utf16().collect();
    if !may_need_fixes(&s) {
        return source.to_string();
    }
    let directives = s.windows(2).any(|w| w == [LBRACE, DOLLAR]);
    let groups = if directives { conditional_groups(&s) } else { Vec::new() };
    let group_at: HashMap<usize, &ConditionalGroup> = groups.iter().map(|g| (g.bounds[0], g)).collect();
    let (mut ranges, mut words) = (Vec::new(), Vec::new());
    let label = scan_source(&s, &group_at, &mut ranges, &mut words);
    if !groups.is_empty() {
        blank_duplicate_begins(&s, &groups, &mut ranges);
        if !label.is_empty() {
            wrap_alternative_statements(&s, &groups, &label, &ranges, &mut words);
        }
    }
    String::from_utf16_lossy(&apply_edits(&s, &ranges, &words))
}
