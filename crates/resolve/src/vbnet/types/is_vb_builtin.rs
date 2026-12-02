//! `is_vb_builtin`: whether a VB.NET type is a built-in one.

use super::{vb_builtin_keyword, VbType};

/// Whether `t` is a VB.NET built-in type, not an array of one (fork `isBuiltin`, vbnet-receivers.ts:110-112).
pub(crate) fn is_vb_builtin(t: &VbType) -> bool {
    !t.array && vb_builtin_keyword(&t.name.to_lowercase()).is_some()
}
