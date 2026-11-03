//! Rebuild every narrowed source span from the same immutable file snapshot.
use crate::tools::explore::{source::{SourcePart,SourceView},session::ExploreLineRange,dedup::{dedupe_range,merge_ranges}};
use super::ClusterRender;
pub(crate) fn dedupe_source_parts(view:&SourceView<'_>,parts:&[SourcePart],served:&[ExploreLineRange])->ClusterRender {
 let mut kept=Vec::new();let mut covered=Vec::new();
 for part in parts {let split=dedupe_range(part.range,served,8);if split.covered.is_empty() {kept.push(part.clone());continue;}covered.extend(split.covered);kept.extend(split.emit.into_iter().filter_map(|r|view.render(r)));}
 ClusterRender{parts:kept,covered:merge_ranges(&covered),shrunk:false}
}
