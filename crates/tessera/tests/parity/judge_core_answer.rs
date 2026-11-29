//! The verdict on two answers to one core query (ADR 0029).
use std::collections::BTreeSet;

use crate::core_entries::core_entries;
use crate::core_verdict::CoreVerdict;

/// Same when both answers show the same entries (core_entries), whatever their wording. Two answers with no
/// entries are NoEntries when either body (its lines before the first `--- ` line) has text, since an answer that
/// says something but names nothing cannot be judged to match; two blank bodies are Same. Otherwise Differ, with
/// the entries only each side shows.
pub fn judge_core_answer(left: &str, right: &str) -> CoreVerdict {
    let (l, r) = (core_entries(left), core_entries(right));
    if l == r && !l.is_empty() {
        return CoreVerdict::Same;
    }
    if l == r {
        return if has_body(left) || has_body(right) { CoreVerdict::NoEntries } else { CoreVerdict::Same };
    }
    let only = |a: &BTreeSet<_>, b: &BTreeSet<_>| a.difference(b).cloned().collect();
    CoreVerdict::Differ { only_left: only(&l, &r), only_right: only(&r, &l) }
}

fn has_body(text: &str) -> bool {
    text.lines().take_while(|l| !l.starts_with("--- ")).any(|l| !l.trim().is_empty())
}
