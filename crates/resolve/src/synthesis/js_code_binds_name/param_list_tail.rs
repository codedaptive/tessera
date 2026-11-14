//! The end of a parameter list that names a name: the name's own type and default, the rest of the list, `)`, a
//! return type and the body or arrow (4fdda779 name-matcher.ts:14073-14077, with the return type of :13798).
//! `js_parameter_list_names.rs` reads the list up to the name.

use super::param_part::{chain_ends, group_end, param_part};
use super::skip_js_space::skip_js_space as ws;

/// `(?:\s*\??\s*:PART*)?(?:\s*=PART*)?(?:\s*,(?:[^()]|PAREN)*)?`: every place the name's own type, default and the
/// rest of the list can end.
pub(super) fn list_rest_ends(text: &str, end: usize) -> Vec<usize> {
    let t = text.as_bytes();
    let mut typed = vec![end];
    let q = ws(text, end);
    let colon = if t.get(q) == Some(&b'?') {
        ws(text, q + 1)
    } else {
        q
    };
    if t.get(colon) == Some(&b':') {
        typed.extend(chain_ends(text, colon + 1, 0, param_part));
    }
    let mut defaulted = typed.clone();
    for &x in &typed {
        let q = ws(text, x);
        if t.get(q) == Some(&b'=') {
            defaulted.extend(chain_ends(text, q + 1, 0, param_part));
        }
    }
    let mut rest = defaulted.clone();
    for &x in &defaulted {
        let q = ws(text, x);
        if t.get(q) == Some(&b',') {
            rest.extend(chain_ends(text, q + 1, 0, |s, k| {
                match *s.as_bytes().get(k)? {
                    b'(' => group_end(s.as_bytes(), k, b'(', b')'),
                    b')' => None,
                    _ => Some(k + 1),
                }
            }));
        }
    }
    rest
}

/// `\)\s*(?::(?:[^=;{}()\n]|PARAM_BRACE)*)?(?:=>|\{)`: the list closes and a body or arrow follows, past a return
/// type that stays on its line.
pub(super) fn closes_list(text: &str, p: usize) -> bool {
    let t = text.as_bytes();
    if t.get(p) != Some(&b')') {
        return false;
    }
    let r = ws(text, p + 1);
    let mut bodies = vec![r];
    if t.get(r) == Some(&b':') {
        bodies.extend(chain_ends(text, r + 1, 0, |s, k| {
            match *s.as_bytes().get(k)? {
                b'{' => group_end(s.as_bytes(), k, b'{', b'}'),
                b'=' | b';' | b'}' | b'(' | b')' | b'\n' => None,
                _ => Some(k + 1),
            }
        }));
    }
    bodies
        .into_iter()
        .any(|x| t[x..].starts_with(b"=>") || t.get(x) == Some(&b'{'))
}
