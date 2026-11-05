//! `build_base`: write a new base tier file through the Kit's bulk path.

use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use corpus_kit::engine::inverted_index_store::IngestPostingsShard;
use corpus_kit::engine::InvertedIndexStore;
use persistence_kit::maintenance::{MaintenancePhase, MaintenanceProgress};
use persistence_kit::Storage;

use super::sidecar_storage::sidecar_storage;
use crate::store::location::remove_database_files;

/// Write the base tier at `path`: the postings of every `(node id, file path, tokens)` in `docs` (the path is not
/// posted). The Kit's `IngestPostingsShard` writes one sorted transaction (9 s for 200k nodes where `index` per node
/// takes 115 s, docs/MOOT-KIT-ISSUES.md item 6), then `merge_shard` imports it into a Kit store with its item index.
///
/// The store is built under a `.tmp` name in WAL mode. After closing the index connection, the Kit attempts to
/// fold its WAL without VACUUM. After all connections close, a file stat rejects a nonempty WAL or a stat error
/// other than a missing file before renaming to `path`. `path` names a new generation; leftovers are cleared first.
/// The base is never edited because readers reload a changed base whole (item 5 there); changes go to the delta tier.
/// A failed build attempts to remove its shard and temporary store.
pub(super) fn build_base(path: &Path, docs: &[(&str, &str, Vec<String>)]) -> Result<(), String> {
    build(path, docs, &|_| {})
}

/// Test seam: invoke the hook with the building path just before the WAL stat.
#[cfg(test)]
pub(super) fn build_base_before_wal_check(
    path: &Path,
    docs: &[(&str, &str, Vec<String>)],
    before_wal_check: &dyn Fn(&Path),
) -> Result<(), String> {
    build(path, docs, before_wal_check)
}

fn build(
    path: &Path,
    docs: &[(&str, &str, Vec<String>)],
    before_wal_check: &dyn Fn(&Path),
) -> Result<(), String> {
    let failed = |what: &str, err: &dyn std::fmt::Display| {
        format!("search sidecar: {what} {}: {err}", path.display())
    };
    let mut name = path.as_os_str().to_owned();
    name.push(".tmp");
    let building = std::path::PathBuf::from(name);
    let mut name = path.as_os_str().to_owned();
    name.push(".shard");
    let shard_path = std::path::PathBuf::from(name);
    let result = (|| {
        for stale in [&shard_path, &building, path] {
            remove_database_files(stale).map_err(|err| failed("clearing", &err))?;
        }
        let text = shard_path
            .to_str()
            .ok_or_else(|| format!("search sidecar: {} is not UTF-8", shard_path.display()))?;
        let mut shard =
            IngestPostingsShard::create(text).map_err(|err| failed("creating shard for", &err))?;
        for (id, _, tokens) in docs {
            let mut freqs: HashMap<String, usize> = HashMap::new();
            for token in tokens {
                *freqs.entry(token.clone()).or_insert(0) += 1;
            }
            shard.add(id, &freqs, tokens.len());
        }
        shard
            .finish()
            .map_err(|err| failed("writing shard for", &err))?;
        let storage: Arc<dyn Storage> = Arc::new(sidecar_storage(&building, 30.0)?);
        let store = InvertedIndexStore::open_for_storage(&storage)
            .map_err(|err| failed("opening base for", &err))?;
        store
            .merge_shard(text)
            .map_err(|err| failed("merging shard for", &err))?;
        drop(store);
        fold_wal(storage.as_ref());
        drop(storage);
        IngestPostingsShard::remove_file(text);
        before_wal_check(&building);
        check_wal(&building)?;
        std::fs::rename(&building, path).map_err(|err| failed("renaming into", &err))?;
        // The temporary database has moved; only its WAL sidecars can remain.
        remove_database_files(&building).map_err(|err| failed("clearing build files for", &err))
    })();
    if result.is_err() {
        let _ = remove_database_files(&shard_path);
        let _ = remove_database_files(&building);
    }
    result
}

fn fold_wal(storage: &dyn Storage) {
    let checkpoint_started = AtomicBool::new(false);
    // The callbacks match src/store/database/wal/truncate_wal.rs, whose helper is private to store's database.
    // After the WalCheckpoint callback, cancellation stops at the Vacuum boundary if the checkpoint succeeds.
    // Ignore the result: preflight can refuse before TRUNCATE, and the checkpoint can fail or be busy.
    // The post-close WAL stat decides whether the main file can be renamed.
    let _ = storage.perform_maintenance(
        Some(&|progress: MaintenanceProgress| {
            if progress.phase == MaintenancePhase::WalCheckpoint {
                checkpoint_started.store(true, Ordering::Relaxed);
            }
        }),
        Some(&|| checkpoint_started.load(Ordering::Relaxed)),
    );
}

fn check_wal(building: &Path) -> Result<(), String> {
    let mut name = building.as_os_str().to_owned();
    name.push("-wal");
    let wal = std::path::PathBuf::from(name);
    match std::fs::metadata(&wal) {
        Ok(metadata) if metadata.len() > 0 => Err(format!(
            "search sidecar: {} contains {} bytes after closing the build",
            wal.display(),
            metadata.len()
        )),
        Ok(_) => Ok(()),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(err) => Err(format!(
            "search sidecar: cannot stat {}: {err}",
            wal.display()
        )),
    }
}
