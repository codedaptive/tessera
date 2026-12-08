//! `stack_completion`: one completion for a stack of layers, from each layer's own.

use crate::database::index_state::IndexCompletion;

/// A stack's completion from its layers' (server spec rules 52 and 56): `Incomplete` when any layer is `Incomplete`,
/// else `Unrecorded` when any layer is `Unrecorded`, else `Complete`. No layers answers `Unrecorded`: nothing records
/// a finished job. Layer order does not matter.
pub(super) fn stack_completion(layers: impl IntoIterator<Item = IndexCompletion>) -> IndexCompletion {
    let mut any_layer = false;
    let mut any_unrecorded = false;
    for layer in layers {
        any_layer = true;
        match layer {
            IndexCompletion::Incomplete => return IndexCompletion::Incomplete,
            IndexCompletion::Unrecorded => any_unrecorded = true,
            IndexCompletion::Complete => {}
        }
    }
    if any_layer && !any_unrecorded {
        IndexCompletion::Complete
    } else {
        IndexCompletion::Unrecorded
    }
}
