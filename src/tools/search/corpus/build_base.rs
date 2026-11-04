//! `build_base`: write a new base tier file through the Kit's bulk path.

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use corpus_kit::engine::inverted_index_store::IngestPostingsShard;
use corpus_kit::engine::InvertedIndexStore;
use persistence_kit::Storage;

use super::sidecar_storage::sidecar_storage;
use crate::store::location::remove_database_files;

/// Write the base tier at `path`: the postings of every `(node id, file path, tokens)` in `docs` (the path is not
/// posted). The Kit's `IngestPostingsShard` writes one sorted transaction (9 s for 200k nodes where `index` per node
/// takes 115 s, docs/MOOT-KIT-ISSUES.md item 6), then `merge_shard` imports it into a Kit store with its item index.
///
/// The store is built under a `.tmp` name in WAL mode, closed, and renamed to `path`, so readers never see a
/// half-written base or change its journal mode. `path` names a new generation; leftovers from a crashed build are
/// cleared first. The base is never edited because readers reload a changed base whole (item 5 there); changes go
/// to the delta tier. A failed build removes its shard and temporary store.
pub(super) fn build_base(path: &Path, docs: &[(&str, &str, Vec<String>)]) -> Result<(), String> {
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
        let mut shard = IngestPostingsShard::create(text)
            .map_err(|err| failed("creating shard for", &err))?;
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
        drop(storage);
        IngestPostingsShard::remove_file(text);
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
