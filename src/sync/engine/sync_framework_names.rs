//! `sync_framework_names`: the frameworks one sync extracts its files with.

use super::sync_run::SyncRun;
use crate::store::StoreError;
use crate::sync::index::detect_framework_names;

/// The fork's sync detection (`4fdda779`, `src/extraction/index.ts`:2424,4054-4058): nothing when the sync extracts
/// no file or is cancelled. Otherwise detection runs over `scanned`, whole-tree discovery's paths, or for a sync of
/// named paths over the paths the store holds after this sync's removals plus `added`, sorted and each once.
pub(super) fn sync_framework_names(
    run: &SyncRun,
    scanned: Option<Vec<String>>,
    added: &[String],
    extracting: bool,
) -> Result<Vec<String>, StoreError> {
    if !extracting || run.cancelled() {
        return Ok(Vec::new());
    }
    let files = match scanned {
        Some(files) => files,
        None => {
            let mut files: Vec<String> = run.store.all_files()?.into_iter().map(|file| file.path).collect();
            files.extend_from_slice(added);
            files.sort();
            files.dedup();
            files
        }
    };
    Ok(detect_framework_names(run.root, &files))
}
