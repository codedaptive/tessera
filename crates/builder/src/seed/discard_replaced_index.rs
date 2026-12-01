//! `discard_replaced_index`: drop the index a registration over a base replaces.
//! Proved by zit_seed_then_register_over_base and zit_pin_then_register_over_base in
//! crates/tessera/tests/sync/builder_register_project.rs.

use std::io::{Error, ErrorKind};
use std::path::Path;

use host_lock::writer::{release_writer_lock, REBUILD_LOCK_FILE, WRITER_LOCK_FILE};
use store::location::database_path;

use super::clear_data_folder::clear_data_folder;
use super::take_root_lock::take_root_lock;

/// The writer-lock mode this call's records carry.
const REGISTER_LOCK_MODE: &str = "register";

/// Drop the index at `database_path(root)`, which an overlay registered over a base is built at, and which an index
/// registered over a base replaces when it was copied in: a copied-in index is not the folder's own (spec rule 11).
/// With no index there, nothing is taken. Takes `rebuild.pid` (so no reader opens it meanwhile) then `writer.pid`
/// (so no writer is mid-index), removes everything in the data folder but `.gitignore` and those two locks, and
/// releases both. `WouldBlock` when a live process holds either lock; an `Other` error when an entry could not be
/// removed. The caller must not hold `root` itself: taking a lock answers Acquired for this process's own record, and
/// this call then releases it.
pub(crate) fn discard_replaced_index(root: &Path) -> std::io::Result<()> {
    let db = database_path(root);
    if !db.exists() {
        return Ok(());
    }
    let in_use = || Error::new(ErrorKind::WouldBlock, format!("the index of {} is in use", root.display()));
    if !take_root_lock(root, REGISTER_LOCK_MODE, REBUILD_LOCK_FILE) {
        return Err(in_use());
    }
    if !take_root_lock(root, REGISTER_LOCK_MODE, WRITER_LOCK_FILE) {
        release_writer_lock(root, REBUILD_LOCK_FILE);
        return Err(in_use());
    }
    let cleared = db.parent().is_some_and(clear_data_folder);
    release_writer_lock(root, WRITER_LOCK_FILE);
    release_writer_lock(root, REBUILD_LOCK_FILE);
    if cleared {
        Ok(())
    } else {
        Err(Error::other(format!("could not remove the index of {}", root.display())))
    }
}
