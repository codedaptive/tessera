//! `closes_list`: a parameter list's `)`, a return type and the body or arrow (4fdda779 name-matcher.ts:14066, its
//! return type replaced as :13794-13795 does).

use super::chain_ends::chain_ends;
use super::group_end::group_end;
use crate::frameworks::object_literal::skip_js_space as ws;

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
