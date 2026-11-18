//! `bind_pattern`: bind a pattern's names to the parts of a value (4fdda779 frameworks/react.ts:1883-1915).

use std::sync::LazyLock;

use regex::Regex;

use super::binding_property::binding_property;
use super::is_identifier::is_identifier;
use super::js_regex::js_regex;
use super::js_trim::js_trim;
use super::loaded::Loaded;
use super::scope_id::ScopeId;
use super::scopes::Scopes;
use crate::frameworks::object_literal::match_bracket;
use super::member_of::member_of;
use super::top_level_items::top_level_items;
use super::without_default::without_default;
use crate::synthesis::js_code_binds_name::skip_js_space;

static WORD: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| js_regex(r"[A-Za-z_$][\w$]*"));

/// Bind the names `pattern` declares to the parts of `value` they take: `{ Page, default: Home }` of a module to its
/// exports, `[{ Page }]` to the first item of a `Promise.all`. A name whose value is not read is bound to `None`, so
/// it never counts as a name of the declaring file.
pub(super) fn bind_pattern(
    scopes: &mut Scopes,
    scope: ScopeId,
    pattern: &str,
    value: Option<Loaded>,
) {
    let p = js_trim(pattern);
    if p.is_empty() {
        return;
    }
    if is_identifier(p) {
        scopes.bind(scope, p, value);
        return;
    }
    let close = if p.starts_with('{') || p.starts_with('[') {
        match_bracket(p, 0)
    } else {
        None
    };
    if close != Some(p.len() - 1) {
        if let Ok(word) = WORD.as_ref() {
            for name in word.find_iter(p) {
                scopes.bind(scope, name.as_str(), None);
            }
        }
        return;
    }
    let array = p.starts_with('[');
    for (index, item) in top_level_items(&p[1..p.len() - 1]).into_iter().enumerate() {
        if item.is_empty() {
            continue;
        }
        if let Some(rest) = item.strip_prefix("...") {
            bind_pattern(scopes, scope, &rest[skip_js_space(rest, 0)..], None);
        } else if array {
            let held = match &value {
                Some(Loaded::Array { items }) => items.get(index).cloned().flatten(),
                _ => None,
            };
            bind_pattern(scopes, scope, without_default(item), held);
        } else if let Some((key, target)) = binding_property(item) {
            let held = member_of(value.clone(), key, scopes);
            bind_pattern(scopes, scope, target, held);
        } else {
            let after_colon = item.find(':').map_or(item, |colon| &item[colon + 1..]);
            bind_pattern(scopes, scope, after_colon, None);
        }
    }
}
