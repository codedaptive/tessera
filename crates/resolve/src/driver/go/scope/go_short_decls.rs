//! `go_short_decls`: the names each `:=` of a blanked Go file declares.

use std::collections::HashMap;
use std::sync::LazyLock;

use regex::Regex;

use super::{add_go_decl, go_capture, go_window, is_go_ident_byte, is_go_type_keyword, GoDecl, GoDeclKind};

/// A header's lead: `if`, `for` or `switch`, after an optional `} else` (fork line 3468).
static HEADER: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^\s*(?:\}\s*else\s+)?(?:if|for|switch)(?:[^A-Za-z0-9_]|$)").ok());
/// A `case` clause's lead (fork line 3468).
static CASE: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^\s*case(?:[^A-Za-z0-9_]|$)").ok());
/// `&pkg.T{` or `T{`: a composite literal's type (fork line 3473).
static LITERAL: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"^[ \t]*&?[ \t]*((?:[A-Za-z_][A-Za-z0-9_]*\.)?[A-Za-z_][A-Za-z0-9_]*)[ \t]*\{").ok()
});
/// `new(T)`: the type `new` allocates (fork line 3474).
static NEW: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"^[ \t]*new\([ \t]*((?:[A-Za-z_][A-Za-z0-9_]*\.)?[A-Za-z_][A-Za-z0-9_]*)[ \t]*\)").ok()
});
/// `pkg.Name(` or `pkg.Name{`: the package a value comes from (fork line 3476).
static FROM: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^[ \t]*&?[ \t]*([A-Za-z_][A-Za-z0-9_]*)\.[A-Za-z_][A-Za-z0-9_]*[ \t]*[({]").ok());

/// Adds the names before every `:=` in `code` (fork `src/resolution/name-matcher.ts:3450-3481`). Each is a header's
/// name when its line leads with `if` / `for` / `switch`, a case's after `case`, else a local. A lone name takes
/// the type a composite literal or `new(T)` writes; every name takes the package a `pkg.Name(…)` value comes from.
pub(super) fn go_short_decls(code: &str, decls: &mut HashMap<String, Vec<GoDecl>>) {
    for (i, _) in code.match_indices(":=") {
        let names = names_before(code.as_bytes(), i);
        let Some(&(_, first)) = names.last() else { continue };
        let lead = &code[code[..first].rfind('\n').map_or(0, |n| n + 1)..first];
        let kind = if is_match(&HEADER, lead) {
            GoDeclKind::Header
        } else if is_match(&CASE, lead) {
            GoDeclKind::Case
        } else {
            GoDeclKind::Local
        };
        let rhs = go_window(code, i + 2, i + 160);
        let literal = go_capture(&LITERAL, rhs).or_else(|| go_capture(&NEW, rhs));
        let type_ = literal.filter(|t| names.len() == 1 && !is_go_type_keyword(t)).map(str::to_string);
        let from = go_capture(&FROM, rhs).map(str::to_string);
        for (end, at) in names {
            let decl = GoDecl { at, kind, body: None, type_: type_.clone(), from: from.clone() };
            add_go_decl(decls, &code[at..end], decl);
        }
    }
}

fn is_match(pattern: &Option<Regex>, text: &str) -> bool {
    pattern.as_ref().is_some_and(|re| re.is_match(text))
}

/// The identifiers of the comma list ending at `at`, read backwards as `(end, start)` pairs; the last is the
/// leftmost. A list stops at a name that starts with a numeral or follows a `.` (fork lines 3454-3464).
fn names_before(code: &[u8], at: usize) -> Vec<(usize, usize)> {
    let blank_before = |mut p: usize| {
        while p > 0 && matches!(code[p - 1], b' ' | b'\t') {
            p -= 1;
        }
        p
    };
    let mut names = Vec::new();
    let mut p = at;
    loop {
        p = blank_before(p);
        let mut s = p;
        while s > 0 && is_go_ident_byte(code[s - 1]) {
            s -= 1;
        }
        if s == p || code[s].is_ascii_digit() || (s > 0 && code[s - 1] == b'.') {
            break;
        }
        names.push((p, s));
        p = blank_before(s);
        if p == 0 || code[p - 1] != b',' {
            break;
        }
        p -= 1;
    }
    names
}
