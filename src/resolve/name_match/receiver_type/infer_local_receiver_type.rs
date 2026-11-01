//! `infer_local_receiver_type`: a receiver's type from its declaration in the function around the call.

use super::enclosing_scope_start_line::enclosing_scope_start_line;
use super::normalize_inferred_type_name::normalize_inferred_type_name;
use super::swift_receiver_matcher::swift_receiver_matcher;
use crate::resolve::context::{file_lines, ResolutionContext};
use crate::resolve::types::UnresolvedRef;
use crate::shared::Language;

/// A generated or minified line (one multi-KB statement) holds no hand-written declaration; it is skipped.
const MAX_LINE: usize = 10_000;

/// The type of `receiver` read from the nearest line, scanning back from the call to the start of the function around
/// it, that declares it (fork `inferLocalReceiverType`): a constructed local, a `try`/`await` initializer, an annotated
/// binding or a typed parameter (`swift_receiver_matcher`), the first that normalizes to a simple name. Bounded to the enclosing
/// function so another function's variable of the same name cannot type it. `None` when nothing declares it there or
/// the file cannot be read.
///
/// Swift only: the fork's per-language patterns for the other languages (and its CFML, PHP property and Go declaration
/// readers) come with those languages; the fork's incremental-scan memo changes no answer and is not kept.
pub(crate) fn infer_local_receiver_type(
    receiver: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<String> {
    if r.language != Language::Swift {
        return None;
    }
    let declares = swift_receiver_matcher(receiver)?;
    let lines = file_lines(ctx, &r.file_path)?;
    if lines.is_empty() {
        return None;
    }
    let call = (r.line.max(1) as usize - 1).min(lines.len() - 1);
    let start = (enclosing_scope_start_line(r, ctx).max(1) as usize - 1).min(call);
    lines[start..=call]
        .iter()
        .rev()
        .filter(|line| !line.is_empty() && line.len() <= MAX_LINE)
        .find_map(|line| {
            declares(line)
                .iter()
                .find_map(|raw| normalize_inferred_type_name(raw))
        })
}
