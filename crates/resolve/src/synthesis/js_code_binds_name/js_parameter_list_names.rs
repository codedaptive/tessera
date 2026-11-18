//! A parameter list that names a name, never a control-flow head (4fdda779 name-matcher.ts:13777-13796, the `param`
//! pattern of localBindingPatterns :14062-14068, with PARAM_BRACE, PARAM_PART and PARAM_MODIFIERS).
//!
//! The fork's pattern leans on look-arounds Rust's `regex` lacks, so it is read here by hand, keeping its language:
//! from each `(` (`(?=\()`) not after `if`, `while`, `for`, `switch` or `with` (the look-behind), earlier parameters
//! (binding, optional type or default, `,`), then the name with its modifiers, optional type, default and the rest of
//! the list, `)`, an optional return type, and `=>` or `{`. Where the pattern can stop at several places (a type's
//! pieces, the rest of the list) every one is tried, so the answer is the regex's `test`. Offsets are bytes.

use std::collections::BTreeSet;

use super::chain_ends::chain_ends;
use super::closes_list::closes_list;
use super::group_end::group_end;
use crate::frameworks::object_literal::is_js_space;
use super::list_rest_ends::list_rest_ends;
use super::param_part::param_part;
use crate::frameworks::object_literal::skip_js_space as ws;

/// PARAM_MODIFIERS: a TypeScript parameter property's modifiers (name-matcher.ts:14038).
const MODIFIERS: [&str; 5] = ["public", "private", "protected", "readonly", "override"];
/// The look-behind's heads: a `(` after one opens a condition, not a parameter list.
const CONTROL_HEADS: [&str; 5] = ["if", "while", "for", "switch", "with"];

fn is_word(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// Whether some parameter list in `text` names `name` (the fork's `jsParameterListPattern(name, '').test(text)`).
pub(super) fn js_parameter_list_names(text: &str, name: &str) -> bool {
    text.match_indices('(')
        .any(|(open, _)| !after_control_head(text, open) && list_names(text, open, name))
}

/// `(?<!\b(?:if|while|for|switch|with)\s*)`: a keyword ends right before the blanks before `open`.
fn after_control_head(text: &str, open: usize) -> bool {
    let before = text[..open].trim_end_matches(is_js_space).as_bytes();
    CONTROL_HEADS.iter().any(|head| {
        before.ends_with(head.as_bytes())
            && (before.len() == head.len() || !is_word(before[before.len() - head.len() - 1]))
    })
}

fn list_names(text: &str, open: usize, name: &str) -> bool {
    let mut heads = BTreeSet::from([ws(text, open + 1)]);
    let mut queue: Vec<usize> = heads.iter().copied().collect();
    while let Some(head) = queue.pop() {
        for next in earlier_parameter_ends(text, head) {
            if heads.insert(next) {
                queue.push(next);
            }
        }
    }
    heads
        .into_iter()
        .flat_map(|head| named_at(text, head, name))
        .any(|end| {
            let tails: BTreeSet<usize> = list_rest_ends(text, end).into_iter().collect();
            tails.into_iter().any(|tail| closes_list(text, tail))
        })
}

/// `(?:(?:public|private|…)\s+)*`: where the name or binding after each run of modifiers starts.
fn modifier_ends(text: &str, p: usize) -> Vec<usize> {
    chain_ends(text, p, 0, |t, k| {
        let rest = &t[k..];
        let len = MODIFIERS.iter().find(|m| rest.starts_with(*m))?.len();
        let after = ws(t, k + len);
        (after > k + len).then_some(after)
    })
}

/// `[\w$]+` from `p`, greedy: what follows a binding or the name is never a word character.
fn word_end(t: &[u8], p: usize) -> Option<usize> {
    let len = t[p.min(t.len())..]
        .iter()
        .take_while(|&&b| is_word(b) || b == b'$')
        .count();
    (len > 0).then_some(p + len)
}

/// One earlier parameter and its `,`: where the next parameter starts, past the blanks.
fn earlier_parameter_ends(text: &str, head: usize) -> Vec<usize> {
    let t = text.as_bytes();
    let mut bindings: Vec<usize> = modifier_ends(text, head)
        .into_iter()
        .filter_map(|m| {
            word_end(
                t,
                if text[m..].starts_with("...") {
                    m + 3
                } else {
                    m
                },
            )
        })
        .collect();
    bindings.extend(group_end(t, head, b'{', b'}'));
    bindings.extend(group_end(t, head, b'[', b']'));
    let mut ends = Vec::new();
    for binding in bindings {
        let q = ws(text, binding);
        let mut tails = vec![q];
        let typed = if t.get(q) == Some(&b'?') {
            ws(text, q + 1)
        } else {
            q
        };
        if matches!(t.get(typed), Some(b':')) {
            tails.extend(chain_ends(text, typed + 1, 1, param_part));
        }
        if t.get(q) == Some(&b'=') {
            tails.extend(chain_ends(text, q + 1, 1, param_part));
        }
        ends.extend(
            tails
                .into_iter()
                .filter(|&e| t.get(e) == Some(&b','))
                .map(|e| ws(text, e + 1)),
        );
    }
    ends
}

/// `PARAM_MODIFIERS NAME(?![\w$])`: where the name ends, for each run of modifiers before it.
fn named_at(text: &str, head: usize, name: &str) -> Vec<usize> {
    let t = text.as_bytes();
    modifier_ends(text, head)
        .into_iter()
        .filter(|&m| text[m..].starts_with(name))
        .map(|m| m + name.len())
        .filter(|&end| t.get(end).is_none_or(|&b| !is_word(b) && b != b'$'))
        .collect()
}
