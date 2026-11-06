//! `ReferenceResolver::via_rust_path`: a Rust path resolved through the modules.

use super::ReferenceResolver;
use crate::rust::scope::rust_path_target;
use crate::rust::RustCx;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;

impl ReferenceResolver<'_> {
    /// A Rust reference written as a path (`crate::m::Item`, `self::sub::Item`, `super::m::func`) as the item the path
    /// names through the project's modules (`rust_path_target`), at 0.9 by import: the Rust step of the fork's import
    /// strategy (`resolveRustPathReference`), which the driver asks for Rust (Coord-resolve ruling (b)). It settles the
    /// common-name re-exports (`pub use self::read::read`) name matching would land on the wrong namesake of. `None`
    /// when the path names no module the project holds (`Widget::new`: `Widget` is a struct), so associated-function
    /// calls and variant paths fall through.
    pub(super) fn via_rust_path(&self, r: &UnresolvedRef) -> Option<ResolvedRef> {
        if r.language != Language::Rust || !r.reference_name.contains("::") {
            return None;
        }
        let target = rust_path_target(r, RustCx { ctx: self.ctx, memo: &self.rust })?;
        Some(ResolvedRef::new(r, &target.id, 0.9, ResolvedBy::Import))
    }
}
