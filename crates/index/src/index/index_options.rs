//! `IndexOptions`: how `index_repo` runs a cold build.

use ::source_files::ScanConfig;
use ::repo_state::Vcs;

/// The settings of one cold build. Defaults use every core but one for extraction (at least one), a
/// `files_per_batch` of 0 (one file per transaction in `index_repo` and syncs, `COLD_BUILD_FILES_PER_BATCH` in
/// `build_project_index`), the clock read once at the start, stored references resolved over the store, and no git
/// state recorded. A sync (`sync_repo`, `sync_paths`) takes the same settings.
#[derive(Clone)]
pub struct IndexOptions<'a> {
    /// Explicit discovery settings, authoritative even when empty. `None` loads `codegraph.json` at the project
    /// entry points; low-level `index_repo`, `sync_repo` and `sync_paths` use zero-config settings without loading.
    pub scan: Option<ScanConfig>,
    /// Extraction threads; 0 is the machine's parallelism less one (the calling thread writes), at least one.
    pub threads: usize,
    /// How many files may be extracted ahead of the writer; 0 is four per thread. Results wait in discovery order
    /// for the writer, so this bounds what a build holds in memory however slow one file is.
    pub window: usize,
    /// File bundles per store transaction. In `index_repo` and syncs 0 is 1, to keep write transactions short for
    /// concurrent readers; `build_project_index` takes 0 as `COLD_BUILD_FILES_PER_BATCH`.
    /// `Store::write_batch` accepts several files in one transaction; a larger value trades transaction size
    /// and lock duration for fewer commits.
    pub files_per_batch: usize,
    /// The `indexed_at` every record gets, in milliseconds since the epoch; `None` reads the clock once at the
    /// start. Fixed, two builds of the same tree store the same rows.
    pub indexed_at: Option<i64>,
    /// Whether the stored references are resolved after the writes (`resolve_step`: a `StoreContext` over the store
    /// and the root, with a `JsImportResolver`); `false` leaves them pending, and the result says resolution did
    /// not run. A cold build runs callback synthesis only when resolution ran.
    pub resolve: bool,
    /// Pending references read per resolution batch; 0 is `DEFAULT_RESOLVE_BATCH` (5,000).
    pub resolve_batch: usize,
    /// The version-control system HEAD and the dirty paths are read through (`begin_git_index_state`,
    /// `finish_git_index_state`); `None` records no git state.
    pub git: Option<&'a dyn Vcs>,
}

impl Default for IndexOptions<'_> {
    fn default() -> Self {
        IndexOptions {
            scan: None,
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
