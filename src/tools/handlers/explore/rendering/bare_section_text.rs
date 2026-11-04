//! Selection prices bare gaps; optional gap names are funded only after source has fit.
use crate::tools::explore::source::{join_parts_with_named_gaps, SourcePart};
pub(crate) fn bare_section_text(parts: &[SourcePart]) -> String {
    join_parts_with_named_gaps("", parts, &[], Some(0))
}
