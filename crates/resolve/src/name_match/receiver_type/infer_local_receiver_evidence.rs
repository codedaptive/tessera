//! `infer_local_receiver_evidence`: a receiver's type, read from its declaration, with the line that supplied it.

use super::enclosing_scope_start_line::enclosing_scope_start_line;
use super::js_receiver_matcher::js_receiver_matcher;
use super::normalize_inferred_type_name::normalize_inferred_type_name;
use super::objc_receiver_matcher::objc_receiver_matcher;
use super::python_receiver_matcher::python_receiver_matcher;
use super::rust_receiver_matcher::rust_receiver_matcher;
use super::swift_receiver_matcher::swift_receiver_matcher;
use ::resolve_base::context::file_lines;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;

/// Skip lines over 10,000 units to bound regex work on generated statements. Rust, Python, the JS family and
/// Objective-C count UTF-16 units, matching the fork's source strings (`line.length`, name-matcher.ts:23621); Swift
/// counts bytes.
const MAX_LINE: usize = 10_000;

/// Swift, Rust, Python, TypeScript, JavaScript, TSX, JSX and Objective-C (fork `inferLocalReceiverType`); other
/// languages answer `None`.
/// Scans nearest line first, bounded by the enclosing function (to line one outside any), and then in the language's
/// pattern order. The 1-based evidence line lets Rust discard a declaration hidden by the binding its exclusive reader
/// found.
pub(crate) fn infer_local_receiver_evidence(
    receiver: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<(String, usize)> {
    let declares: Box<dyn Fn(&str) -> Vec<String>> = match r.language {
        Language::Swift => Box::new(swift_receiver_matcher(receiver)?),
        Language::Rust => Box::new(rust_receiver_matcher(receiver)?),
        Language::Python => Box::new(python_receiver_matcher(receiver)?),
        Language::Typescript | Language::Javascript | Language::Tsx | Language::Jsx => {
            Box::new(js_receiver_matcher(receiver)?)
        }
        Language::Objc => Box::new(objc_receiver_matcher(receiver)?),
        _ => return None,
    };
    let lines = file_lines(ctx, &r.file_path)?;
    let call = usize::try_from(r.line.max(1))
        .ok()?
        .saturating_sub(1)
        .min(lines.len().checked_sub(1)?);
    let start = usize::try_from(enclosing_scope_start_line(r, ctx).max(1))
        .ok()?
        .saturating_sub(1)
        .min(call);
    lines[start..=call]
        .iter()
        .enumerate()
        .rev()
        .filter(|(_, line)| {
            !line.is_empty()
                && match r.language {
                    Language::Swift => line.len() <= MAX_LINE,
                    _ => line.encode_utf16().take(MAX_LINE + 1).count() <= MAX_LINE,
                }
        })
        .find_map(|(offset, line)| {
            declares(line)
                .iter()
                .find_map(|raw| normalize_inferred_type_name(raw))
                .map(|name| (name, start + offset + 1))
        })
}
