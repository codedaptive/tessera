//! `parse_default_binding`: the default name of an import.

use super::ident_end::ident_end;
use super::skip_whitespace::skip_whitespace;

/// An identifier not followed by an identifier character or `{`, then optional whitespace and an optional comma with
/// whitespace, at `i`: the name and the position after. A default binding is never followed by `{`, so the `${` of a
/// code generator's `` `import ${name} from '${src}'` `` is no binding.
pub(super) fn parse_default_binding(s: &str, i: usize) -> Option<(String, usize)> {
    let end = ident_end(s, i)?;
    if s[end..].starts_with('{') {
        return None;
    }
    let after = skip_whitespace(s, end);
    let after = match s[after..].strip_prefix(',') {
        Some(rest) => skip_whitespace(s, s.len() - rest.len()),
        None => after,
    };
    Some((s[i..end].to_string(), after))
}
