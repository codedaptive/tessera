use super::{
    batch_paths, normalize_grep_prefix, rank_paths, rg_program, run_rg_batch, searchable_paths,
    CappedHits, GrepError, GrepOptions, RawSearchResult,
};
use ::server_core::projects::ProjectHandle;
use crate::grep::lookup::js_pattern_error;
use crate::grep::result::GrepTruncated;
use ::tool_support::handlers::focus::in_focus;
use ::tool_support::project::IndexedProject;
use std::collections::HashMap;

/// Port of grep-core.ts `searchStage` with `withIndexDb`'s pattern check on an already-open project.
/// Batches run sequentially rather than concurrently; the cap retains hits by their ranked order.
pub(crate) fn search_stage(
    project: &IndexedProject,
    pattern: &str,
    opts: &GrepOptions,
) -> Result<(RawSearchResult, HashMap<String, usize>), GrepError> {
    if !opts.fixed {
        if let Some(message) = js_pattern_error(pattern, opts.ignore_case) {
            return Err(GrepError::Pattern(message));
        }
    }
    let prefix = normalize_grep_prefix(opts.in_prefix.as_deref().unwrap_or(""));
    let scoped: Vec<_> = project
        .graph()
        .store()
        .all_files()
        .map_err(|error| GrepError::Failed(error.to_string()))?
        .into_iter()
        .map(|file| file.path)
        .filter(|path| prefix.is_empty() || in_focus(path, Some(std::slice::from_ref(&prefix))))
        .collect();
    if !prefix.is_empty() && scoped.is_empty() {
        return Err(GrepError::Scope(format!(
            "nothing indexed under \"{prefix}/\" (or any path prefix)"
        )));
    }
    let files: Vec<_> = scoped
        .into_iter()
        .filter(|path| in_focus(path, opts.focus.as_deref()))
        .collect();
    let ranks = rank_paths(&files);
    let mut capped = CappedHits::new(ranks.clone(), opts.max_hits);
    let rg = rg_program(
        opts.rg_path.as_deref(),
        std::env::var("CODEGRAPH_RG").ok().as_deref(),
    );
    let mut args = ["--json", "-a", "--no-config", "--max-depth", "0"]
        .map(str::to_owned)
        .to_vec();
    if opts.ignore_case {
        args.push("-i".into());
    }
    if opts.fixed {
        args.push("-F".into());
    }
    args.extend(["-e".to_owned(), pattern.to_owned()]);
    let searchable = searchable_paths(project.root(), &files);
    let mut unreadable = searchable.skipped;
    for batch in batch_paths(&searchable.paths, opts.batch_bytes) {
        unreadable += run_rg_batch(&rg, project.root(), &args, &batch, |hit| capped.add(hit))?;
    }
    let hits = capped.kept();
    let dropped = capped.total - hits.len();
    Ok((
        RawSearchResult {
            pattern: pattern.to_owned(),
            files_searched: files.len(),
            hits,
            truncated: GrepTruncated {
                files: unreadable,
                hits: dropped,
            },
        },
        ranks,
    ))
}
