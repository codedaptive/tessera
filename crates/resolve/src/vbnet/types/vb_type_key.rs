//! `vb_type_key`: the key two VB.NET types are compared by.

use super::{vb_builtin_keyword, VbType};

/// A type's key for comparing two of them: the built-in keyword or the lowercased name, `[]` after it for an array
/// (fork `typeKey`, vbnet-receivers.ts:104-108).
pub(crate) fn vb_type_key(t: &VbType) -> String {
    let lower = t.name.to_lowercase();
    let base = vb_builtin_keyword(&lower).unwrap_or(&lower);
    format!("{base}{}", if t.array { "[]" } else { "" })
}
