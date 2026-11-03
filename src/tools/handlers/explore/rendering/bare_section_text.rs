//! Selection prices bare gaps; optional gap names are funded only after source has fit.
use crate::tools::explore::source::{SourcePart,join_parts_with_named_gaps};
pub(crate) fn bare_section_text(parts:&[SourcePart])->String {join_parts_with_named_gaps("",parts,&[],Some(0))}
