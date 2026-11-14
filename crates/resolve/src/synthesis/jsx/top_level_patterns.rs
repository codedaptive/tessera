//! `top_level_patterns` and `patterns_bind`: the destructuring patterns a file declares at its top, and whether
//! one binds a name (4fdda779 callback-synthesizer.ts:2392-2431).

use std::sync::LazyLock;

use regex::Regex;

use super::binding_element_at::binding_element_at;
use super::code_scan::{matching_closer, pos};
use super::destructures::occurrences;

/// Where a destructuring declaration's pattern opens: `const {`, `let [` (the fork's
/// `DESTRUCTURING_DECLARATION`; its leading `\b` is checked by hand, as JavaScript's ASCII one).
static DESTRUCTURING_DECLARATION: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"(?:const|let|var)\s*[{\[]"));

/// The patterns `code` destructures at its top, as (opener, closer) byte offsets: a declaration's outside every
/// brace, so in no function, class or block, and never a top-level callback's parameter. Only braces are counted:
/// JSX text may hold a stray `(` or `[`, never a `{` that opens no expression, and `code` (`jsx_code`) balances
/// them.
pub(super) fn top_level_patterns(code: &str) -> Vec<(isize, isize)> {
    let Ok(re) = DESTRUCTURING_DECLARATION.as_ref() else {
        return Vec::new();
    };
    let bytes = code.as_bytes();
    let mut patterns = Vec::new();
    let mut depth = 0i64;
    let mut at = 0;
    for m in re.find_iter(code) {
        let word_before = m.start() > 0 && is_word(bytes[m.start() - 1]);
        if word_before {
            continue;
        }
        for &b in &bytes[at..m.start()] {
            match b {
                b'{' => depth += 1,
                b'}' => depth -= 1,
                _ => {}
            }
        }
        at = m.start();
        if depth != 0 {
            continue;
        }
        let open = pos(m.end() - 1);
        let close = matching_closer(code, open);
        if close > open {
            patterns.push((open, close));
        }
    }
    patterns
}

/// Whether one of `patterns` in `code` binds `name` (`binding_element_at`), so not in a declaration of `require(…)`
/// or `import(…)`.
pub(super) fn patterns_bind(code: &str, patterns: &[(isize, isize)], name: &str) -> bool {
    patterns.iter().any(|&(open, close)| {
        let (Ok(open), Ok(close)) = (usize::try_from(open), usize::try_from(close)) else {
            return false;
        };
        occurrences(code, name, open, close).any(|at| binding_element_at(code, pos(at), pos(name.len())))
    })
}

/// JavaScript's `\w`, which `\b` reads.
fn is_word(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}
