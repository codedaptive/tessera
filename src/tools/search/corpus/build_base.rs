//! `build_base`: write a new base tier file in one pass.

use std::collections::HashMap;
use std::path::Path;

use corpus_kit::engine::inverted_index_store::IngestPostingsShard;

use super::pad_item::pad_item;
use super::pads_for::pads_for;
use super::sidecar_storage::sidecar_storage;
use crate::store::location::remove_database_files;

/// Write the base tier at `path`: the postings of every `(node id, file path, tokens)` in `docs` (the path is not
/// posted) plus `pads_for` padding documents, through the Kit's `IngestPostingsShard` (one sorted transaction: 9 s
/// for 200k nodes where `index` per node takes 115 s, docs/MOOT-KIT-ISSUES.md item 6).
///
/// The file is built under a `.tmp` name, put in WAL mode (so a reader's PersistenceKit connection, which sets WAL,
/// never rewrites it), closed, and renamed to `path`: a reader never sees a half-written base. `path` is a new
/// generation's name, so nothing has it open; a file left there by a rebuild that crashed is deleted first. The
/// shard has no index on item id (item 7 there), which is why a base is never edited: changes go to the delta tier.
pub(super) fn build_base(path: &Path, docs: &[(&str, &str, Vec<String>)]) -> Result<(), String> {
    let failed = |what: &str, err: &dyn std::fmt::Display| {
        format!("search sidecar: {what} {}: {err}", path.display())
    };
    let mut name = path.as_os_str().to_owned();
    name.push(".tmp");
    let building = std::path::PathBuf::from(name);
    for stale in [&building, path] {
        remove_database_files(stale).map_err(|err| failed("clearing", &err))?;
    }
    let text = building
        .to_str()
        .ok_or_else(|| format!("search sidecar: {} is not UTF-8", building.display()))?;
    let mut shard = IngestPostingsShard::create(text).map_err(|err| failed("creating", &err))?;
    for (id, _, tokens) in docs {
        let mut freqs: HashMap<String, usize> = HashMap::new();
        for token in tokens {
            *freqs.entry(token.clone()).or_insert(0) += 1;
        }
        shard.add(id, &freqs, tokens.len());
    }
    for index in 0..pads_for(docs.len() as i64) {
        let (id, tokens) = pad_item(index);
        shard.add(&id, &HashMap::from([(tokens[0].clone(), 1)]), 1);
    }
    shard.finish().map_err(|err| failed("writing", &err))?;
    drop(sidecar_storage(&building, 30.0)?);
    std::fs::rename(&building, path).map_err(|err| failed("renaming into", &err))?;
    // The WAL files of the build, if SQLite left any; the build itself is gone already.
    let _ = remove_database_files(&building);
    Ok(())
}
