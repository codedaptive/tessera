//! `go_func_params`: the receivers, parameters and results every Go `func` binds in its body.

use std::collections::HashMap;
use std::sync::LazyLock;

use regex::Regex;

use super::{add_go_decl, go_keywords, go_param_names, go_signature, go_window, GoDecl, GoDeclKind};

/// What before a `func` makes it a type: `[]func`, `*func`, `) func` (a result type), `chan func`, `chan<- func`.
static TYPE_BEFORE: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?:[\]*)]|(?:^|[^A-Za-z0-9_])chan(?:[ \t]*<-)?)[ \t]*$").ok());

/// Adds each named parameter of every `func` with a body as a `Param` bound in that body (fork
/// `src/resolution/name-matcher.ts:3515-3526`). A `func` the 8 bytes before it mark as a type is skipped, whatever
/// brace follows it.
pub(super) fn go_func_params(code: &str, decls: &mut HashMap<String, Vec<GoDecl>>) {
    for at in go_keywords(code, "func") {
        let before = go_window(code, at.saturating_sub(8), at);
        if TYPE_BEFORE.as_ref().is_some_and(|re| re.is_match(before)) {
            continue;
        }
        let Some((groups, body)) = go_signature(code, at + 4) else { continue };
        for (from, to) in groups {
            for (name, name_at, type_) in go_param_names(code, from, to) {
                let decl = GoDecl {
                    at: name_at,
                    kind: GoDeclKind::Param,
                    body: Some(body),
                    type_: Some(type_),
                    from: None,
                    callee: None,
                    value: None,
                };
                add_go_decl(decls, &name, decl);
            }
        }
    }
}
