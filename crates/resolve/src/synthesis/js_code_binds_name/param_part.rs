//! One piece of a parameter's type or default, and the balanced groups it can hold (4fdda779
//! name-matcher.ts:14021-14036: PARAM_PAREN, PARAM_BRACE, PARAM_BRACKET, PARAM_ANGLE, PARAM_PART).
//!
//! Each of these patterns has one parse from a given start: every alternative starts with a character of its own
//! (the fork's comment at :14027-14034 says so for PART), a group ends at its first closer, and `=` before `>` is
//! always `=>`. So each is a scan that answers the one end, `None` where the pattern fails. Offsets are bytes; a char
//! past ASCII is stepped over a byte at a time, which every class here treats alike.

use super::is_js_space::is_js_space;

fn js_space_at(t: &str, p: usize) -> bool {
    t.get(p..)
        .and_then(|rest| rest.chars().next())
        .is_some_and(is_js_space)
}

/// `\((?:[^()]|\([^()]*\))*\)` and its `{}` and `[]` forms: the end past the group opened at `p`, two levels deep.
pub(super) fn group_end(t: &[u8], p: usize, open: u8, close: u8) -> Option<usize> {
    let mut k = p + 1;
    loop {
        match *t.get(k)? {
            b if b == close => return Some(k + 1),
            b if b == open => {
                k += 1;
                loop {
                    match *t.get(k)? {
                        b if b == close => break,
                        b if b == open => return None,
                        _ => k += 1,
                    }
                }
                k += 1;
            }
            _ => k += 1,
        }
    }
}

/// `=>|=(?!>)`: an `=` at `k` is `=>` when a `>` follows.
fn equals_end(t: &[u8], k: usize) -> usize {
    if t.get(k + 1) == Some(&b'>') {
        k + 2
    } else {
        k + 1
    }
}

/// `<(?!\s)(?:=>|=(?!>)|[^<>=]|<(?:=>|=(?!>)|[^<>=])*>)*>`: the end past the type arguments opened at `p`.
fn angle_end(text: &str, p: usize) -> Option<usize> {
    if js_space_at(text, p + 1) {
        return None;
    }
    let t = text.as_bytes();
    let mut k = p + 1;
    loop {
        match *t.get(k)? {
            b'=' => k = equals_end(t, k),
            b'>' => return Some(k + 1),
            b'<' => {
                k += 1;
                loop {
                    match *t.get(k)? {
                        b'=' => k = equals_end(t, k),
                        b'>' => break,
                        b'<' => return None,
                        _ => k += 1,
                    }
                }
                k += 1;
            }
            _ => k += 1,
        }
    }
}

/// PARAM_PART at `p`: `=>`, `=`, any char but `,(){}[]<>=`, a `<` before a blank, a `>` before a blank or `=`, or a
/// balanced group. `None` where none starts.
pub(super) fn param_part(text: &str, p: usize) -> Option<usize> {
    let t = text.as_bytes();
    match *t.get(p)? {
        b'=' => Some(equals_end(t, p)),
        b'<' if js_space_at(text, p + 1) => Some(p + 1),
        b'<' => angle_end(text, p),
        b'>' if js_space_at(text, p + 1) || t.get(p + 1) == Some(&b'=') => Some(p + 1),
        b'(' => group_end(t, p, b'(', b')'),
        b'{' => group_end(t, p, b'{', b'}'),
        b'[' => group_end(t, p, b'[', b']'),
        b',' | b')' | b'}' | b']' | b'>' => None,
        _ => Some(p + 1),
    }
}

/// Every end of `step` repeated at least `min` times from `p`, in order. Each step has one end, so the repetitions
/// form one chain; the pattern after it may follow any of them.
pub(super) fn chain_ends(
    text: &str,
    p: usize,
    min: usize,
    step: impl Fn(&str, usize) -> Option<usize>,
) -> Vec<usize> {
    let mut ends = Vec::new();
    let mut k = p;
    let mut count = 0;
    loop {
        if count >= min {
            ends.push(k);
        }
        match step(text, k) {
            Some(next) if next > k => k = next,
            _ => return ends,
        }
        count += 1;
    }
}
