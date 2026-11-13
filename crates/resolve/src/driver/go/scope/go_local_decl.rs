//! `go_local_decl`: the Go local or parameter a name means at a position.

use super::{go_scopes_of, GoDecl, GoScopeIndex};

/// The parameter or local of the Go function around `line` (1-based) and `column` (0-based, in bytes of the line)
/// that `name` means there, if any (fork `goLocalDecl` and `goLocalDeclAt`, `src/resolution/name-matcher.ts:
/// 3359-3372`). Go gives an identifier the innermost block declaring it, from the end of its declaration on, so of
/// the ranges strictly holding the position the one starting last wins. A line past the file's end reads as its end.
pub(crate) fn go_local_decl(index: &GoScopeIndex, name: &str, line: u32, column: usize) -> Option<GoDecl> {
    if !index.decls.contains_key(name) {
        return None;
    }
    let line_start = usize::try_from(line)
        .ok()
        .and_then(|l| index.line_starts.get(l.checked_sub(1)?).copied())
        .unwrap_or(index.code.len());
    let at = line_start + column;
    let mut found: Option<&(usize, usize, GoDecl)> = None;
    let scopes = go_scopes_of(index, name);
    for scope in scopes.iter() {
        if at > scope.0 && at < scope.1 && found.is_none_or(|f| scope.0 > f.0) {
            found = Some(scope);
        }
    }
    found.map(|scope| scope.2.clone())
}
