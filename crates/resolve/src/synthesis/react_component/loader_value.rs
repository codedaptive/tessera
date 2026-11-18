//! `loader_value`: what a function resolves to when called (4fdda779 frameworks/react.ts:1632-1643, with
//! `parameterPattern` :1696-1704).

use super::bind_pattern::bind_pattern;
use super::block_value::block_value;
use super::function_parts::function_parts;
use super::identifier_len::identifier_len;
use super::loaded::Loaded;
use super::scope_id::ScopeId;
use super::scopes::Scopes;
use crate::frameworks::object_literal::match_bracket;
use super::top_level_items::top_level_items;
use super::value_of::value_of;
use crate::synthesis::js_code_binds_name::skip_js_space;

/// The value of the function `text` called with `param` for its first parameter, in a scope over `outer`: its
/// expression body's value, or what the first `return` of its block hands back. `None` for a function this does not
/// read, and for anything that is no function.
pub(super) fn loader_value(
    text: &str,
    outer: ScopeId,
    param: Option<Loaded>,
    scopes: &mut Scopes,
) -> Option<Loaded> {
    let parts = function_parts(text)?;
    let scope = scopes.open(Some(outer));
    let mut first = Some(param);
    for p in top_level_items(parts.params) {
        bind_pattern(scopes, scope, parameter_pattern(p), first.take().flatten());
    }
    if parts.block {
        block_value(parts.body, scope, scopes)
    } else {
        value_of(parts.body, scope, scopes)
    }
}

/// A parameter's binding pattern without its type or default: `{ default: Page }` of `{ default: Page }: Module`.
fn parameter_pattern(param: &str) -> &str {
    let param = param
        .strip_prefix("...")
        .map_or(param, |rest| &rest[skip_js_space(rest, 0)..]);
    if param.starts_with('{') || param.starts_with('[') {
        return match_bracket(param, 0).map_or("", |close| &param[..=close]);
    }
    &param[..identifier_len(param)]
}
