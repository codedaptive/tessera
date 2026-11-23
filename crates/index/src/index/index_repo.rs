//! `index_repo`: the cold build of one repository root into the store.

use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::index_repo_with::index_repo_with;
use super::index_seams::IndexSeams;
use super::{now_ms, stamp_index_build, stamp_index_state, IndexOptions, IndexProgress, IndexResult};
use ::search::SearchSink;
use ::store::Store;
use ::store::StoreError;

/// The fork's `indexAll`: discovers the in-scope files under `root`, sorts them, and detects frameworks once
/// before extraction (`4fdda779`, `src/extraction/index.ts`:2505-2515). Each worker rebuilds its resolvers from
/// those names (`index.ts`:2618-2622), extracts with `extract_one_with`, and hands the bundles over through
/// the store's writer in sorted path order, `files_per_batch` files per transaction, while later files are still
/// being extracted (`run_watched_pool`, on the system clock). Each file has the fork's parse budget from when a
/// worker takes it, `IndexSeams::default`'s: `parse_budget` of its size on disk in bytes where the fork counts the JS
/// string length (10 s, plus 10 s per whole 100,000, at most 20 s: `src/extraction/parse-pool.ts`:73-75, 140-143), or
/// of 0 bytes when it cannot be read. A file with no result after `ABANDON_MULTIPLIER` (3, parse-pool.ts:87)
/// budgets is not waited for: it is recorded with its text, no nodes and a `parse_error` "Parse timed out after
/// Nms" (`timed_out_bundle`) and counted errored, and its worker's late result is dropped (fork `onHardTimeout`
/// and `recordParseFailure`, `src/extraction/parse-pool.ts`:507-520, `index.ts`:2725-2738). The fork's retry pass
/// for timed-out files is not run. Then, unless `options.resolve` is off, resolves the stored references over the store
/// (`resolve_step`) and, when resolution ran, synthesizes callback edges over the resolved graph
/// (`synthesize_store`, `synthesis_step`), setting `SYNTHESIS_PENDING_KEY` to `"0"` when that succeeded. A build
/// deletes no graph row it did not write (resolution deletes only the reference rows it resolved). The segment
/// vocabulary depends on what the store held at the start (fork `src/index.ts`:681, 715-722, 858-865): a store with
/// no nodes is fresh, and its vocabulary is cleared and refilled by the node writes; over an existing graph (or one
/// whose counts cannot be read) the vocabulary is kept, and a build that succeeded prunes the names no node carries any
/// more. `progress` is called on this thread: initially and per accepted file in discovery's loop, per file
/// handed over, per file that finished while an earlier one is still awaited, once for a file past its budget, per
/// batch written, before and after resolution, before synthesis and, when it succeeded, after it (`Linking`); and
/// while the build waits for the search rebuild, once per wake (once per file read or sidecar progress report when no
/// second reader opens), from the files the rebuild reads and the sidecar's progress (`rebuild_with_progress`), a
/// pulse: a report of the current phase with current and total 0 and no file.
/// `cancel` stops after the file being handed over, and the files being extracted stop at their next check point
/// (one handed over after that is recorded `Failed` with a `kernel_cancelled` error; results not handed over are
/// dropped): what was written stays written, resolution does not run, and the result says `cancelled`. An absent scan uses
/// zero-config settings here; only project entry points load `codegraph.json`.
///
/// Around the writes: with `options.git`, the git state is begun before discovery and, when the build succeeded,
/// finished (`begin_git_index_state`, `finish_git_index_state`, as a full write); whether the store is fresh is read
/// before the git state is begun. `INDEX_STATE_KEY` is set to "indexing" right after the git state is begun, and a
/// fresh store's vocabulary is cleared after it. After resolution and synthesis, a successful build over an existing
/// graph prunes the vocabulary (`Store::prune_name_segment_vocab`). Cancelled or not, `search` is rebuilt from every
/// node the store holds after extraction, on its own store reader beside resolution, synthesis and the prune (after them when no reader opens); its
/// stamp is taken after the prune, so it is the revision the prune leaves; a sidecar failure is a warning in the
/// result. A build that succeeded stamps its frameworks before the git state is finished (`stamp_indexed_frameworks`), reusing the post-scan detection only when the store's files are the scanned paths and the files that detection probed are unchanged, and detecting again over the store's files otherwise (`stamp_frameworks`). A build
/// that succeeded with at least one file indexed then stamps `INDEXED_WITH_VERSION_KEY` and
/// `INDEXED_WITH_EXTRACTION_VERSION_KEY` (`stamp_index_build`) with the same `indexed_at` its rows got. Last,
/// `INDEX_STATE_KEY` gets how the build ended (`stamp_index_state`); a build that returns an error before then
/// leaves "indexing".
///
/// Errors: a store write during extraction that fails ends the build with that error; a file's own failure never
/// does. A store error during resolution does not: the extraction's rows stand, the result's `resolution` is
/// `ResolutionOutcome::Failed` and `success` is false. A synthesis failure, or a failure to clear the pending flag
/// after it, is a warning in the result, never an error or `success = false`. A failed stamp write, vocabulary clear
/// or prune is ignored: it is neither an error nor a warning, and `success` stays as it was.
pub fn index_repo(
    root: &Path,
    store: &Store,
    options: &IndexOptions,
    search: &mut (dyn SearchSink + Send),
    progress: &mut dyn FnMut(&IndexProgress),
    cancel: Option<&AtomicBool>,
) -> Result<IndexResult, StoreError> {
    let indexed_at = options.indexed_at.unwrap_or_else(now_ms);
    let options = IndexOptions { indexed_at: Some(indexed_at), ..options.clone() };
    let result = index_repo_with(root, store, &options, search, progress, cancel, IndexSeams::default())?;
    // The fork treats the stamp as advisory and never fails an index over it, so a failed write is dropped.
    stamp_index_build(&result, &mut |key, value| {
        let _ = store.set_metadata(key, value, indexed_at);
    });
    // Advisory like the fork's end-of-index reconcile (`src/index.ts`:915-944), so a failed write is dropped.
    stamp_index_state(&result, &mut |key, value| {
        let _ = store.set_metadata(key, value, indexed_at);
    });
    Ok(result)
}
