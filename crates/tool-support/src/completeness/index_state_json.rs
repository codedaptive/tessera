//! `index_state_json`: the index states an answer was read from, as JSON.

use ::store::LayerState;
use serde_json::{json, Value};

/// An array with one `{"folder", "revision", "writes"}` object per layer, top layer first, keys in that order
/// (SPEC-codegraph-server rule 53). `folder` is the folder the layer's index belongs to: its database file sits at
/// `<folder>/<data dir>/tessera.db`, so it is the file's grandparent, or its parent when it has none, or the path
/// itself when it has neither. `revision` is the recorded revision, or null when none is recorded or it is empty.
pub fn index_state_json(states: &[LayerState]) -> Value {
    Value::Array(
        states
            .iter()
            .map(|state| {
                let path = state.layer.path();
                let folder = path.parent().map(|parent| parent.parent().unwrap_or(parent)).unwrap_or(path);
                let revision = state.recorded_revision.as_deref().filter(|r| !r.is_empty());
                json!({"folder": folder.to_string_lossy(), "revision": revision, "writes": state.writes})
            })
            .collect(),
    )
}
