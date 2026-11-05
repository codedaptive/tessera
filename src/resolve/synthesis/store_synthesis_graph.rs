//! Store-backed synthesis read state (fork 4fdda779, callback-synthesizer.ts).

use std::sync::Mutex;

use crate::store::{Store, StoreError};

/// Public Store reads for synthesis, with the first read error retained for the write gate (4fdda779).
pub struct StoreSynthesisGraph<'a> {
    pub(super) store: &'a Store,
    pub(super) error: Mutex<Option<StoreError>>,
}
