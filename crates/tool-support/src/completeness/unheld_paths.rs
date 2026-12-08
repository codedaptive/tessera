//! `unheld_paths`: how many of the repository's paths an open project's sparse folder does not hold.
//! No sibling test: it needs a real project over a real working copy (team rule 11, kinds of test). The ZITs
//! `zit_callers_unheld_sparse` and `zit_callers_unheld_full` (crates/tessera/tests/tools/partial_folder.rs) prove it
//! through the callers answer;
//! `rit_unlinked_read_failure_is_a_tool_failure` (handlers/symbols/neighbour_answer_tests.rs) proves it keeps the
//! answer's pending store error.

use ::server_core::projects::ProjectHandle;

use crate::folder::{is_partial_index, unheld_path_count};
use crate::project::IndexedProject;

/// The paths of the repository the project's folder does not hold (`unheld_path_count`), which the `not-indexed`
/// reason counts (SPEC-codegraph-server rule 46). 0 for an overlay, whose base answers for those paths
/// (SPEC-codegraph-server rule 3), and for a folder that is not partial (`is_partial_index`, cached per index
/// state, so a full folder pays no listing). `is_partial_index` reads the index state, which takes the graph's
/// pending store error; the error an earlier read of the answer recorded is put back, so the answer still reports it.
pub fn unheld_paths(project: &IndexedProject) -> usize {
    if project.has_base() {
        return 0;
    }
    let graph = project.graph();
    let pending = graph.take_error();
    let partial = is_partial_index(project);
    if let Some(error) = pending {
        graph.record_error(error);
    }
    if !partial {
        return 0;
    }
    unheld_path_count(project.root())
}
