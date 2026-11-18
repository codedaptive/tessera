//! `list_rest_ends`: where a parameter list that names a name can go on to its `)`: the name's own type and default,
//! then the rest of the list (4fdda779 name-matcher.ts:14065-14066). `js_parameter_list_names.rs` reads the list up
//! to the name; `closes_list.rs` reads the `)` and what follows it.

use super::chain_ends::chain_ends;
use super::group_end::group_end;
use super::param_part::param_part;
use crate::frameworks::object_literal::skip_js_space as ws;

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
