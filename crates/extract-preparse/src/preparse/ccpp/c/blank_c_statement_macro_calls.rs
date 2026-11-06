//! `blank_c_statement_macro_calls`: the fork's `blankCStatementMacroCalls`.

use super::super::mask::RawStrings;
use super::statement_macro_head;
use ::source_files::js::js_trim;
use ::source_files::js::js_view;
use ::source_files::js::line_ranges;
use ::source_files::js::quoted_paren_close;


/// Blank an iterator macro call in statement position, `list_for_each_entry(pos, head, member) {` (or an ALL-CAPS
/// block macro, `PG_FOREACH(reg) {`), leaving the block as a bare compound statement. Indented only; a lowercase or
/// ALL-CAPS name, no keyword; its parentheses balance on the line or within five continuation lines (no `;` or
/// brace among them); then `{`, or a next line starting with a letter, `_` or `{`. Raw strings are masked. C only:
/// in C++ the same shape is a snake_case constructor.
pub(crate) fn blank_c_statement_macro_calls(units: &[u16]) -> Vec<u16> {
    let raw = RawStrings::mask(units);
    let view = js_view(&raw.masked);
    let ranges = line_ranges(&view);
    let mut out = raw.masked.clone();
    let line = |k: usize| &view[ranges[k].0..ranges[k].1];
    let content = |l: &[u8]| js_trim(l.strip_suffix(b"\r").unwrap_or(l)).to_vec();
    let mut changed = false;
    let mut i = 0;
    while i < ranges.len() {
        let current = line(i);
        let Some((ident, open)) = statement_macro_head(current) else {
            i += 1;
            continue;
        };
        let mut end_line = i;
        let mut close = quoted_paren_close(current, open);
        if close.is_none() {
            if current.contains(&b';') {
                i += 1;
                continue;
            }
            let mut depth = paren_depth(current, open);
            let mut j = i + 1;
            while j <= i + 5 && j < ranges.len() && close.is_none() {
                match continue_scan(line(j), &mut depth) {
                    Ok(Some(k)) => {
                        close = Some(k);
                        end_line = j;
                    }
                    Ok(None) => {}
                    Err(()) => break,
                }
                j += 1;
            }
        }
        let Some(close) = close else {
            i += 1;
            continue;
        };
        let end_text = line(end_line);
        let after = content(&end_text[close + 1..]);
        if after.is_empty() {
            let next = (end_line + 1..ranges.len()).find(|&n| !content(line(n)).is_empty());
            let starts = next.and_then(|n| content(line(n)).first().copied());
            if !starts.is_some_and(|b| b.is_ascii_alphabetic() || b == b'_' || b == b'{') {
                i += 1;
                continue;
            }
        } else if after != b"{" {
            i += 1;
            continue;
        }
        let blank = |out: &mut Vec<u16>, from: usize, to: usize, keep_cr: bool| {
            out[from..to].iter_mut().filter(|u| !(keep_cr && **u == u16::from(b'\r'))).for_each(|u| *u = u16::from(b' '));
        };
        let (s, e) = ranges[i];
        if end_line == i {
            blank(&mut out, s + ident, s + close + 1, false);
        } else {
            blank(&mut out, s + ident, e, true);
            for k in i + 1..end_line {
                blank(&mut out, ranges[k].0, ranges[k].1, true);
            }
            blank(&mut out, ranges[end_line].0, ranges[end_line].0 + close + 1, true);
            i = end_line;
        }
        changed = true;
        i += 1;
    }
    if !changed {
        return units.to_vec();
    }
    raw.restore(out)
}

/// The parentheses still open at the end of the head line, literals skipped (braces do not stop this scan).
fn paren_depth(line: &[u8], open: usize) -> i32 {
    let mut depth = 0;
    let mut k = open;
    while k < line.len() {
        let ch = line[k];
        if ch == b'"' || ch == b'\'' {
            k += 1;
            while k < line.len() && line[k] != ch {
                k += if line[k] == b'\\' { 2 } else { 1 };
            }
        } else if ch == b'(' {
            depth += 1;
        } else if ch == b')' {
            depth -= 1;
        }
        k += 1;
    }
    depth
}

/// One continuation line: the `)` that closes the call, nothing yet, or `Err` at a `;` or a brace.
fn continue_scan(line: &[u8], depth: &mut i32) -> Result<Option<usize>, ()> {
    let mut k = 0;
    while k < line.len() {
        let ch = line[k];
        if ch == b'"' || ch == b'\'' {
            k += 1;
            while k < line.len() && line[k] != ch {
                k += if line[k] == b'\\' { 2 } else { 1 };
            }
        } else if matches!(ch, b';' | b'{' | b'}') {
            return Err(());
        } else if ch == b'(' {
            *depth += 1;
        } else if ch == b')' {
            *depth -= 1;
            if *depth == 0 {
                return Ok(Some(k));
            }
        }
        k += 1;
    }
    Ok(None)
}
