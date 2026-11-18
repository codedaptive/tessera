//! `orphans_text`: one orphans call's answer from its read arguments (fork index.ts `orphansToolHandler`'s body after
//! the arguments are read).

use super::OrphansArgs;
use crate::io::{search_project, OrphansIoOver};
use crate::orphans::{run_orphans, OrphansIo, SearchHits};
use crate::store::orphans_store_over;
use ::server_core::projects::ProjectHandle;
use ::store::{EdgeReads, FileReads, NodeReads, ReferenceReads, StoreError};
use ::tool_support::project::IndexedProject;
use std::path::Path;
use vcs::{GitVcs, Revision, Vcs};

/// Runs `run_orphans` on the opened project and returns its answer as is: the text (guidance included), or `Err` only
/// for a failed store read. The pre-image is read from git at the merge base, the sources from the project's files,
/// the mentions through the indexed-text search. Public so the CLI can print the answer, or `✗ <message>` on a store
/// failure, as the fork's CLI does (extension.ts:58-60 at 4fdda779).
pub fn orphans_text(project: &IndexedProject, args: &OrphansArgs) -> Result<String, StoreError> {
    let search = |pattern: &str, max_hits: usize| search_project(project, pattern, max_hits);
    orphans_text_over(&GitVcs::default(), project.graph().store(), &search, project.root(), args)
}

/// `orphans_text` over any version control, store reads and text search: the seam the unit tests drive over fakes.
/// `reads` serves both the orphan queries and the index-currency file reads.
pub(super) fn orphans_text_over<R: NodeReads + EdgeReads + ReferenceReads + FileReads>(
    vcs: &dyn Vcs,
    reads: &R,
    search: &dyn Fn(&str, usize) -> Result<SearchHits, String>,
    root: &Path,
    args: &OrphansArgs,
) -> Result<String, StoreError> {
    let io = |merge_base: &Revision| -> Box<dyn OrphansIo + '_> {
        Box::new(OrphansIoOver { vcs, root, merge_base: merge_base.clone(), search })
    };
    run_orphans(vcs, &orphans_store_over(reads), reads, &io, root, args)
}
