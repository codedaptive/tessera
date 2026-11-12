//! `rust_typed_owner`: whether a Rust path goes through a type, and the `use`s binding a type written alone.

use crate::rust::modules::rust_visible_use_at;
use crate::rust::modules::RustVisibleUse;
use crate::rust::RustCx;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

/// What `rust_typed_owner` finds of a path's next-to-last segment.
#[derive(Debug)]
pub(crate) struct TypedOwner {
    /// The segment is a type (CamelCase; Rust names its modules in snake_case), outside a `use`'s path.
    pub typed: bool,
    /// A typed path of two segments: the type written alone.
    pub lone_type: bool,
    /// For a type written alone, the `use`s that bind it where the path is written.
    pub owner_use: Option<RustVisibleUse>,
}

/// The owner of the path `segs` (at least two segments), written at `offset` of `r`'s file
/// (name-matcher.ts:11179-11185); with `variants` (a `use`'s path) never typed. `None` refuses the path: through a type
/// outside a call, through `Self`, or through a type written alone that no project `use` binds there.
pub(crate) fn rust_typed_owner(
    segs: &[String],
    variants: bool,
    offset: usize,
    r: &UnresolvedRef,
    cx: RustCx,
) -> Option<TypedOwner> {
    let owner = &segs[segs.len() - 2];
    let typed = !variants && owner.starts_with(|c: char| c.is_ascii_uppercase());
    let lone_type = typed && segs.len() == 2;
    let owner_use = if lone_type { rust_visible_use_at(owner, &r.file_path, offset, cx) } else { None };
    if typed
        && (r.reference_kind != ReferenceKind::Edge(EdgeKind::Calls)
            || owner == "Self"
            || (lone_type && owner_use.as_ref().is_none_or(|u| u.paths.is_empty())))
    {
        return None;
    }
    Some(TypedOwner { typed, lone_type, owner_use })
}
