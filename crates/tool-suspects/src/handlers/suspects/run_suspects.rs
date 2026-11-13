//! `run_suspects`: one suspects call from its raw arguments to the answer text.

use super::{parse_suspects_args, SuspectsFormat};
use crate::suspects::{find_suspects, format_suspects, suspects_json_text, SuspectOptions};
use resolve_base::context::ResolutionContext;
use serde_json::{Map, Value};
use store::{EdgeReads, NodeReads, StoreError};

/// The body of the fork's `suspectsTool.handle` after project resolution: a refused argument is answered with its
/// guidance text, otherwise the ranked suspects in the asked format, with no trailing newline. Only a failed store
/// read is an `Err`. A count past `usize::MAX` saturates, which lists everything there is.
pub fn run_suspects<R: NodeReads + EdgeReads>(
    reads: &R,
    context: &dyn ResolutionContext,
    args: &Map<String, Value>,
) -> Result<String, StoreError> {
    let args = match parse_suspects_args(args) {
        Ok(args) => args,
        Err(guidance) => return Ok(guidance),
    };
    let options = SuspectOptions {
        limit: args.limit.map(saturating_usize),
        max_edges_per_target: saturating_usize(args.max_edges_per_target),
    };
    let suspects = find_suspects(reads, context, &options)?;
    Ok(match args.format {
        SuspectsFormat::Text => format_suspects(&suspects),
        SuspectsFormat::Json => suspects_json_text(&suspects),
    })
}

fn saturating_usize(count: u64) -> usize {
    usize::try_from(count).unwrap_or(usize::MAX)
}
