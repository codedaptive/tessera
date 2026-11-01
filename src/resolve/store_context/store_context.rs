//! `StoreContext`: a `ResolutionContext` over the store and the project root.

use std::path::PathBuf;
use std::sync::Mutex;

use crate::store::{Store, StoreError};

/// The `ResolutionContext` a build resolves against (the fork's store-backed context): the graph reads go to the
/// index database, the file reads (`read_file`, `file_exists`, `is_directory`, `list_directories`) to the project
/// root on disk, indexed or not. Build it with `StoreContext::new`.
///
/// The trait's reads cannot fail, so a store error makes the read answer empty and is kept: the first one waits in
/// `take_error`, which the store driver checks after each batch.
pub struct StoreContext<'a> {
    pub(super) store: &'a Store,
    pub(super) root: PathBuf,
    pub(super) error: Mutex<Option<StoreError>>,
}
