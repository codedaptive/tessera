//! Skeleton signatures intentionally use JavaScript trim; they do not turn indentation changes into verbatim proof.
use crate::explore::session::ExploreLineRange;
use crate::explore::source::SourcePart;
use crate::explore::source::SourceView;
use ::search::search::is_js_whitespace;
pub(crate) fn adaptive_signature(
    view: &SourceView<'_>,
    line: u32,
    numbered: bool,
) -> Option<SourcePart> {
    let signature = view.line(line)?.trim_matches(is_js_whitespace);
    if signature.is_empty() {
        return None;
    }
    Some(SourcePart {
        range: ExploreLineRange {
            start: line,
            end: line,
        },
        text: if numbered {
            format!("{line}\t{signature}")
        } else {
            signature.into()
        },
    })
}
