//! `go_var_decls`: the names every `var` and `const` of a blanked Go file declares.

use std::collections::HashMap;

use super::{go_closing, go_keywords, go_var_spec, GoDecl};

/// Adds the names of each `var` / `const` declaration (fork `src/resolution/name-matcher.ts:3502-3514`): the one
/// spec after the keyword, or in a `( … )` group the spec on each line outside the brackets of a value spanning
/// several (`http.MethodHead,` in a `[]string{…}` is no name).
pub(super) fn go_var_decls(code: &str, decls: &mut HashMap<String, Vec<GoDecl>>) {
    let bytes = code.as_bytes();
    let mut keywords: Vec<usize> = go_keywords(code, "var").into_iter().map(|at| at + 3).collect();
    keywords.extend(go_keywords(code, "const").into_iter().map(|at| at + 5));
    keywords.sort_unstable();
    for after in keywords {
        let mut start = after;
        while matches!(bytes.get(start), Some(b' ' | b'\t')) {
            start += 1;
        }
        if bytes.get(start) != Some(&b'(') {
            go_var_spec(code, start, decls);
            continue;
        }
        let end = go_closing(code, start);
        go_var_spec(code, start + 1, decls);
        let mut depth = 0i64;
        for (i, &c) in bytes.iter().enumerate().take(end).skip(start + 1) {
            match c {
                b'(' | b'[' | b'{' => depth += 1,
                b')' | b']' | b'}' => depth -= 1,
                b'\n' if depth == 0 => go_var_spec(code, i + 1, decls),
                _ => {}
            }
        }
    }
}
