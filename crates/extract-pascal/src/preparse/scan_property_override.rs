//! `scan_property_override`: pascal-preparse.ts:416-427.

use super::chars::{COLON, LBRACKET};
use super::class_before::class_before;
use super::is_ident_start::is_ident_start;
use super::semicolon_end::semicolon_end;
use super::skip_trivia::skip_trivia;
use super::unit_at::unit_at;
use super::word_end::word_end;

/// A property override longer than this, up to its `;`, is not one.
const MAX_OVERRIDE_LENGTH: usize = 500;

/// After a `property` keyword running from `start` to `property_end`, recognize a property override, which names an
/// inherited property without its type to publish it or change a specifier (`property OwnsObjects;`, `property
/// Cursor default crIBeam;`, `property Color stored IsColorStored;`), and push its range, keyword (or the `class`
/// before it) to `;`, onto `ranges`. A name followed by `:` or by an index list (`property Items[Index: Integer]: T`)
/// declares a property the grammar knows. Returns the index to resume scanning from.
pub(crate) fn scan_property_override(
    s: &[u16],
    start: usize,
    property_end: usize,
    ranges: &mut Vec<(usize, usize)>,
) -> usize {
    let name_start = skip_trivia(s, property_end);
    if !is_ident_start(unit_at(s, name_start)) {
        return property_end;
    }
    let i = skip_trivia(s, word_end(s, name_start + 1));
    let next = unit_at(s, i);
    if next == COLON || next == LBRACKET {
        return property_end;
    }
    let Some(end) = semicolon_end(s, i, MAX_OVERRIDE_LENGTH) else {
        return property_end;
    };
    ranges.push((class_before(s, start).unwrap_or(start), end));
    end
}
