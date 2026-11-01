//! `IndexOptions`: how `index_repo` runs a cold build.

use crate::extract::ScanConfig;
use crate::sync::Git;

/// The settings of one cold build. `IndexOptions::default()` is the zero-config build: every core but one
/// extracting, one file per transaction, the clock read once at the start, the stored references resolved over the
/// store (as the fork's `indexAll` does), and no git state recorded. A sync (`sync_repo`, `sync_paths`) takes the
/// same settings.
pub struct IndexOptions<'a> {
    /// The project's discovery settings (`codegraph.json`'s `include`, `exclude`, `includeIgnored`, `extensions`).
    pub scan: ScanConfig,
    /// Extraction threads; 0 is the machine's parallelism less one (the calling thread writes), at least one.
    pub threads: usize,
    /// How many files may be extracted ahead of the writer; 0 is four per thread. Results wait in discovery order
    /// for the writer, so this bounds what a build holds in memory however slow one file is.
    pub window: usize,
    /// File bundles per store transaction; 0 is 1. One file per transaction is the store's policy for its readers
    /// (each hold on SQLite's write lock stays short) until the store lane's `store-write-batching` gives its bulk
    /// path; `Store::write_batch` takes several, and a larger value trades readers' wait for build speed.
    pub files_per_batch: usize,
    /// The `indexed_at` every record gets, in milliseconds since the epoch; `None` reads the clock once at the
    /// start. Fixed, two builds of the same tree store the same rows.
    pub indexed_at: Option<i64>,
    /// Whether the stored references are resolved after the writes (`resolve_step`: a `StoreContext` over the store
    /// and the root, with a `JsImportResolver`); `false` leaves them pending, and the result says resolution did
    /// not run.
    pub resolve: bool,
    /// Pending references read per resolution batch; 0 is 5,000.
    pub resolve_batch: usize,
    /// The git the commit stamp and the dirty paths are read through (`begin_git_index_state`); `None` records no
    /// git state.
    pub git: Option<&'a dyn Git>,
}

impl Default for IndexOptions<'_> {
    fn default() -> Self {
        IndexOptions {
            scan: ScanConfig::default(),
            threads: 0,
            window: 0,
            files_per_batch: 0,
            indexed_at: None,
            resolve: true,
            resolve_batch: 0,
            git: None,
        }
    }
}
