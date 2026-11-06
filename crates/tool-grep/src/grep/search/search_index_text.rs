use super::{search_stage, GrepError, GrepOptions, RawSearchResult};
use ::tool_support::project::IndexedProject;

/// Port of grep-core.ts `searchIndexText`: search and cap current hits without freshness or symbol lookups.
pub fn search_index_text(
    project: &IndexedProject,
    pattern: &str,
    opts: &GrepOptions,
) -> Result<RawSearchResult, GrepError> {
    let (raw, _) = search_stage(project, pattern, opts)?;
    Ok(raw)
}
