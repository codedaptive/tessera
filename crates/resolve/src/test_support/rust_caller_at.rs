//! `RustCaller::at`: a reference at a fixture position.

use ::resolve_base::test_support::uref;
use super::RustCaller;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;
use ::shared::ReferenceKind;

impl RustCaller {
    /// A reference to `name` written at `line`, `column` of the caller, from `fn f`.
    pub(crate) fn at(
        &self,
        name: &str,
        kind: ReferenceKind,
        line: u32,
        column: u32,
    ) -> UnresolvedRef {
        let mut r = uref(
            &self.node("src/caller.rs", 6).id,
            name,
            kind,
            "src/caller.rs",
            Language::Rust,
            line,
        );
        r.column = column;
        r
    }
}
