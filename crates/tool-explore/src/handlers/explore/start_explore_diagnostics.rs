//! Start call-local instrumentation with the raw limit, independent of process-environment access.
use super::explore_file_limits::ExploreFileLimits;
use crate::explore::diagnostics::ExploreDiagnostics;
use crate::explore::diagnostics::ExploreOutputBudget;
use crate::explore::session::ExploreProjectState;

pub(crate) fn start_explore_diagnostics(
    setting: Option<&str>,
    query: &str,
    project_root: &str,
    budget: ExploreOutputBudget,
    limits: &ExploreFileLimits,
    indexed_files: usize,
    prior: Option<&ExploreProjectState>,
) -> Option<ExploreDiagnostics> {
    let mut diagnostics = ExploreDiagnostics::start(
        setting,
        query,
        project_root,
        budget,
        limits.pin_cap,
        indexed_files,
    )?;
    diagnostics.set_max_files(limits.raw);
    diagnostics.note_session(prior);
    Some(diagnostics)
}
