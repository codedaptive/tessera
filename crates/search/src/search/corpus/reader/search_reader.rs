//! `SearchReader`: the server's side of the search sidecar.

use std::path::PathBuf;
use std::sync::Arc;

use persistence_kit::{RowStore, SqliteStorage};

use super::reader_view::ReaderView;

/// Reads the search sidecar of one index while the builder writes it. It writes no rows and no schema: it never calls
/// the Kit's `open` (as `Store::open_reader` does not, docs/MOOT-KIT-ISSUES.md item 3), opens the Kit's tiers
/// read-only to build in-memory snapshots and drops their stores after loading. It holds no transaction between
/// calls, so it never blocks the writer (WAL). Its connections can leave an empty file behind in one race with a
/// discard; `SearchReader::open` says when. Each use checks the
/// generations in `search_meta` first (`refresh`) and reloads only the tier that changed. Calls run one at a time
/// (`&mut self`); a server that wants searches side by side opens several readers.
pub struct SearchReader {
    /// The sidecar file.
    pub(super) sidecar: PathBuf,
    /// The identity of the file opened (`file_identity`), to notice a discard.
    pub(super) identity: (u64, u64),
    /// The sidecar's storage, held (never called) because it owns the connection `rows` runs on.
    pub(super) _storage: SqliteStorage,
    /// The Kit's row interface on the sidecar file.
    pub(super) rows: Arc<dyn RowStore>,
    /// What the last `refresh` read; `None` until the first.
    pub(super) view: Option<ReaderView>,
}
