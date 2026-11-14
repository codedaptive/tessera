//! `may_need_fixes`: the fork's `MAY_NEED_FIXES` test (pascal-preparse.ts:74, :994).

use extract_base::is_js_whitespace;

use super::chars::{DOLLAR, LBRACE, LBRACKET};

/// Whether `s` can hold anything to fix at all (the scan decides): a directive (`{$`), an attribute (`[`), a `for var`
/// loop, a property override, an anonymous record, a re-raise or a label (only a `goto` needs one). This is the
/// fork's `/\{\$|\[|\bfor\s+var\b|\bproperty\b|\brecord\b|\braise\b|\bgoto\b/i`: without the `u` flag, `\b` and the
/// case folding are ASCII only (a whole word is a maximal run of `[A-Za-z0-9_]`), and `\s` is JavaScript's whitespace.
pub(crate) fn may_need_fixes(s: &[u16]) -> bool {
    if s.contains(&LBRACKET) || s.windows(2).any(|w| w == [LBRACE, DOLLAR]) {
        return true;
    }
    let mut i = 0;
    let mut previous_for = None; // the end of the last word when it was `for`
    while i < s.len() {
        if !is_word(s[i]) {
            i += 1;
            continue;
        }
        let start = i;
        while i < s.len() && is_word(s[i]) {
            i += 1;
        }
        let word = String::from_utf16_lossy(&s[start..i]).to_ascii_lowercase();
        if matches!(word.as_str(), "property" | "record" | "raise" | "goto") {
            return true;
        }
        if word == "var" && previous_for.is_some_and(|end| start > end && spaces(&s[end..start])) {
            return true;
        }
        previous_for = (word == "for").then_some(i);
    }
    false
}

/// JavaScript's `\w` without the `u` flag.
fn is_word(c: u16) -> bool {
    u8::try_from(c).is_ok_and(|b| b.is_ascii_alphanumeric() || b == b'_')
}

/// Whether every unit of `gap` is one JavaScript's `\s` matches.
fn spaces(gap: &[u16]) -> bool {
    gap.iter().all(|&c| char::from_u32(u32::from(c)).is_some_and(is_js_whitespace))
}
