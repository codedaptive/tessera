//! `close_index_state`: mark a killed full index complete after the sync that recovered it.

use ::store::Store;
use crate::index::index_state_value;
use crate::status_facts::{parse_index_state, IndexState, INDEX_STATE_KEY};

/// The fork's sync repair (`4fdda779`, `src/index.ts`:1866-1868): when the stored `INDEX_STATE_KEY` reads as
/// `IndexState::Indexing`, the marker a killed full index leaves, it is set to `IndexState::Complete`, stamped
/// `indexed_at`. Any other or absent state is left as it is. A read or write error is ignored (the fork ignores a
/// write error, `/* advisory */`, :1867).
pub(super) fn close_index_state(store: &Store, indexed_at: i64) {
    let Ok(raw) = store.metadata(INDEX_STATE_KEY) else {
        return;
    };
    if parse_index_state(raw.as_deref()) == Some(IndexState::Indexing) {
        let _ = store.set_metadata(INDEX_STATE_KEY, index_state_value(IndexState::Complete), indexed_at);
    }
}
