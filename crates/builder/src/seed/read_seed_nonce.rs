//! `read_seed_nonce`: the nonce in the index a root has (fork 4fdda779 project-registry.ts:452-470).
//! Its sibling test covers the roots with no store to read; reading a matching nonce from a real store is proved by
//! the sync integration tests.

use std::path::Path;

use store::location::{classify_db_file, database_path_in, DbFileKind};
use store::Store;

use super::SEED_NONCE_KEY;
use crate::folder::index_folder;

/// The seed nonce in `root`'s index database in `folder` (None is the default folder, `index_folder`), read through
/// a reader: None when there is no database, the path is not a file holding a store version (a directory, a file
/// that is not SQLite, a SQLite file with no store version), it holds no nonce or an empty one, or it cannot be read, since an unreadable database never proves it is the
/// seeded one. The fork's `readSeedNonce`; it reads any SQLite file, where this reads only a store. The reader is
/// dropped before this returns.
pub fn read_seed_nonce(root: &Path, folder: Option<&str>) -> Option<String> {
    let db = database_path_in(root, index_folder(folder).as_deref());
    let Ok(DbFileKind::StoreVersion(_)) = classify_db_file(&db) else {
        return None;
    };
    Store::open_reader(&db)
        .ok()?
        .metadata(SEED_NONCE_KEY)
        .ok()
        .flatten()
        .filter(|nonce| !nonce.is_empty())
}
