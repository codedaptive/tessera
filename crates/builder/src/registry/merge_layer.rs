//! The layer record a registration leaves, without the file or the lock.

use super::{ProjectKind, ProjectLayer, RegisterOptions};
use std::io;

/// The layer record of `canonical_root` after a registration by `opts`; Ok(None) means the root has no layer. A
/// root's kind and base are fixed at registration. A root with a layer keeps it, its root set to `canonical_root`,
/// when `opts` names no kind or `Overlay` and no base or the recorded one. A `registered` root with no layer (an
/// index) stays one when `opts` names no kind or `Index` and no base. An unregistered root gets a new layer for
/// `Overlay` with a base, and none when `opts` names no kind or `Index` and no base. Everything else is refused
/// (InvalidInput): a change of a registered root's kind or base, with a message naming its current kind and base;
/// an overlay with no base; a base without `Overlay`.
pub(super) fn merge_layer(
    existing: Option<ProjectLayer>,
    registered: bool,
    canonical_root: &str,
    opts: &RegisterOptions,
) -> io::Result<Option<ProjectLayer>> {
    use ProjectKind::{Index, Overlay};
    let root = canonical_root.to_owned();
    match (existing, opts.kind, opts.base.as_deref()) {
        (Some(layer), None | Some(Overlay), base) if base.is_none_or(|base| base == layer.base) => {
            Ok(Some(ProjectLayer { root, ..layer }))
        }
        (Some(layer), _, _) => {
            Err(refusal(format!("{root} is registered as an overlay over {}", layer.base)))
        }
        (None, None | Some(Index), None) => Ok(None),
        (None, _, _) if registered => Err(refusal(format!("{root} is registered as an index"))),
        (None, Some(Overlay), Some(base)) => {
            Ok(Some(ProjectLayer { root, kind: Overlay, base: base.to_owned() }))
        }
        (None, Some(Overlay), None) => Err(refusal("an overlay is registered over a base".into())),
        (None, _, Some(_)) => Err(refusal("a base belongs only to an overlay".into())),
    }
}

fn refusal(message: String) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}
