//! The layer record a registration leaves, without the file or the lock.

use super::{invalid_input::invalid_input, ProjectKind, ProjectLayer, RegisterOptions};
use std::io;

/// The layer record of `canonical_root` after a registration by `opts`; Ok(None) means the root has no layer. Only a
/// layer record holds a kind and a base, fixed when it is first written. A root with a layer keeps it, its root set to
/// `canonical_root`, when `opts` names no kind or the layer's kind and no base or the layer's base; anything else is
/// refused (InvalidInput) with a message naming its kind and base. A root with no layer keeps none when `opts` names
/// no kind or `Index` and no base, and gets a new layer when `opts` names a kind and a base. Refused (InvalidInput):
/// an overlay with no base, and a base with no kind.
pub(super) fn merge_layer(
    existing: Option<ProjectLayer>,
    canonical_root: &str,
    opts: &RegisterOptions,
) -> io::Result<Option<ProjectLayer>> {
    use ProjectKind::{Index, Overlay};
    let root = canonical_root.to_owned();
    match (existing, opts.kind, opts.base.as_deref()) {
        (Some(layer), kind, base)
            if kind.is_none_or(|kind| kind == layer.kind) && base.is_none_or(|base| base == layer.base) =>
        {
            Ok(Some(ProjectLayer { root, ..layer }))
        }
        (Some(layer), _, _) => Err(invalid_input(format!(
            "{root} is registered as an {} over {}",
            String::from(layer.kind),
            layer.base
        ))),
        (None, None | Some(Index), None) => Ok(None),
        (None, Some(kind), Some(base)) => Ok(Some(ProjectLayer { root, kind, base: base.to_owned() })),
        (None, Some(Overlay), None) => Err(invalid_input("an overlay is registered over a base".into())),
        (None, None, Some(_)) => Err(invalid_input("a base is given with its kind, index or overlay".into())),
    }
}
