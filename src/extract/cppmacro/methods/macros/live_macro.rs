//! `live_macro`: the fork's `liveMacro`.

use super::CppMacro;

/// The macro of `name` in effect at `offset`: its last `#define` before it, unless an `#undef` of it came between.
pub(crate) fn live_macro<'a>(macros: &[&'a CppMacro], undefs: &[(String, usize)], name: &str, offset: usize) -> Option<&'a CppMacro> {
    let mut found: Option<&CppMacro> = None;
    for &m in macros {
        if m.name == name && m.at < offset && found.is_none_or(|f| m.at > f.at) {
            found = Some(m);
        }
    }
    let found = found?;
    let undone = undefs.iter().any(|(u, at)| u == name && *at > found.at && *at < offset);
    (!undone).then_some(found)
}
