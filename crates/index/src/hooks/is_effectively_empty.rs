//! `is_effectively_empty`: a hook body with nothing but a shebang.

/// The fork's `isEffectivelyEmpty`: every line is blank or a shebang, so the hook was only ever the sync block's.
pub(super) fn is_effectively_empty(content: &str) -> bool {
    content.split('\n').map(str::trim).all(|l| l.is_empty() || l.starts_with("#!"))
}
