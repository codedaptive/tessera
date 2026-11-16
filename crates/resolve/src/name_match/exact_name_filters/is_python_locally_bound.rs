//! `is_python_locally_bound`: whether a Python call's own function, or its module, binds the called name.

use std::sync::{Arc, PoisonError};

use super::super::ExactNameMemo;
use super::python_bound_below;
use super::python_memo_from_imports;
use super::python_statement_starts;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Node;
use ::shared::NodeKind;
use ::strip_comments::strip_comments::{strip_comments_for_regex, CommentLang};

/// Whether the function around `r`, or its module at top level, binds `r`'s name above `r`'s line (fork
/// `isPythonLocallyBound`/`pythonLocalBinding`, `name-matcher.ts:4809-4835`): an assignment, a parameter, a `for` or
/// `as` target (`python_bound_below`). The function is the innermost function or method of `r`'s file spanning its
/// line (the first of the smallest span). Where the binding starts is kept per file, function and name in
/// `memo.python`, so the same answer serves a call above the binding and one below it.
pub(crate) fn is_python_locally_bound(r: &UnresolvedRef, ctx: &dyn ResolutionContext, memo: &ExactNameMemo) -> bool {
    let func = ctx
        .get_nodes_in_file(&r.file_path)
        .into_iter()
        .filter(|f| {
            matches!(f.kind, NodeKind::Function | NodeKind::Method) && f.start_line <= r.line && f.end_line >= r.line
        })
        .min_by_key(|f| i64::from(f.end_line) - i64::from(f.start_line));
    let key = (r.file_path.clone(), func.as_ref().map_or_else(String::new, |f| f.id.clone()), r.reference_name.clone());
    let known = memo.python.bound_below.lock().unwrap_or_else(PoisonError::into_inner).get(&key).copied();
    let below = known.unwrap_or_else(|| {
        let below = bound_below(r, func.as_ref(), ctx, memo);
        memo.python.bound_below.lock().unwrap_or_else(PoisonError::into_inner).insert(key, below);
        below
    });
    below.is_some_and(|line| line < i64::from(r.line) - 1)
}

/// `python_bound_below` for `r`'s name in `func`, over `r`'s file: its comment-stripped lines and statement starts,
/// and its `from` imports, each worked out once per file and kept in `memo.python`. The file is read through `memo`.
fn bound_below(r: &UnresolvedRef, func: Option<&Node>, ctx: &dyn ResolutionContext, memo: &ExactNameMemo) -> Option<i64> {
    let file = memo.file(ctx, &r.file_path);
    let text = file.as_deref().map_or("", |f| f.text.as_str());
    let code = Arc::clone(
        memo.python.code.lock().unwrap_or_else(PoisonError::into_inner).entry(r.file_path.clone()).or_insert_with(|| {
            let lines: Vec<String> = strip_comments_for_regex(text, CommentLang::Python)
                .split('\n')
                .map(|l| l.strip_suffix('\r').unwrap_or(l).to_owned())
                .collect();
            let starts = python_statement_starts(&lines);
            Arc::new((lines, starts))
        }),
    );
    let imports = python_memo_from_imports(&r.file_path, ctx, memo);
    python_bound_below(&r.reference_name, func, &code.0, &code.1, &imports)
}
