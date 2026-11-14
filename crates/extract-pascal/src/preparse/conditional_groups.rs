//! `conditional_groups`: pascal-preparse.ts:442-494, with `conditionalKind` (:445-458).

use super::chars::{DOLLAR, LBRACE};
use super::comment_or_string_end::comment_or_string_end;
use super::conditional_group::ConditionalGroup;
use super::lower_slice::lower_slice;
use super::unit_at::unit_at;

/// What a `{$…}` directive does to a conditional.
#[derive(PartialEq)]
enum Kind {
    None,
    Open,
    Else,
    Close,
}

/// Every closed conditional group in `s`, innermost first (in the order their closing directives come). Directives
/// in strings and comments don't count, nor do `(*$…*)` ones, which the grammar reads as comments. A group never
/// closed is left out, and an `{$ELSE}` or `{$ENDIF}` with no group open is ignored.
pub(crate) fn conditional_groups(s: &[u16]) -> Vec<ConditionalGroup> {
    let mut groups = Vec::new();
    let mut open: Vec<ConditionalGroup> = Vec::new();
    let mut i = 0;
    while i < s.len() {
        let Some(k) = comment_or_string_end(s, i) else {
            i += 1;
            continue;
        };
        if s[i] == LBRACE && unit_at(s, i + 1) == DOLLAR {
            match conditional_kind(s, i) {
                Kind::Open => {
                    if let Some(top) = open.last_mut() {
                        if let Some(last) = top.nested.last_mut() {
                            *last = true;
                        }
                    }
                    open.push(ConditionalGroup { bounds: vec![i, k], nested: vec![false] });
                }
                Kind::Else => {
                    if let Some(top) = open.last_mut() {
                        top.bounds.extend([i, k]);
                        top.nested.push(false);
                    }
                }
                Kind::Close => {
                    if let Some(mut top) = open.pop() {
                        top.bounds.extend([i, k]);
                        groups.push(top);
                    }
                }
                Kind::None => {}
            }
        }
        i = k;
    }
    groups
}

/// What the `{$…}` directive at `i` does: its name is the ASCII letters after the `$`, compared without case.
fn conditional_kind(s: &[u16], i: usize) -> Kind {
    let mut j = i + 2;
    while j < s.len() && (97..=122).contains(&(s[j] | 32)) {
        j += 1;
    }
    match lower_slice(s, i + 2, j).as_str() {
        "if" | "ifdef" | "ifndef" | "ifopt" => Kind::Open,
        "else" | "elseif" => Kind::Else,
        "endif" | "ifend" => Kind::Close,
        _ => Kind::None,
    }
}
