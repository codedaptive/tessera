//! `synthesis_inputs`: the indexed files synthesis reads (fork 4fdda779, callback-synthesizer.ts:5622-5638).

use super::has_synthesis_pattern;
use ::resolve_base::context::ResolutionContext;

/// Each file of `ctx.get_all_files()`, in that order, that reads and passes `has_synthesis_pattern` (fork
/// `collectInputs`). The fork also adds the modules a lazy value loads and those a JSX tag is read through; both
/// feed JSX passes not ported here.
pub fn synthesis_inputs(ctx: &dyn ResolutionContext) -> Vec<String> {
    ctx.get_all_files()
        .into_iter()
        .filter(|file| {
            ctx.read_file(file)
                .is_some_and(|content| has_synthesis_pattern(file, &content))
        })
        .collect()
}
