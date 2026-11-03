//! Header cost is charged in the render envelope, not the allocator's flat per-file reservation units.
use crate::tools::{search::js_length,explore::source::file_section_header};
use super::RenderContext;
use super::super::rank::ExploreFileGroup;
pub(crate) fn section_overhead(ctx:&RenderContext<'_>,group:&ExploreFileGroup)->usize {
 let mut names=Vec::new();for n in &group.nodes {let label=format!("{}({})",n.name,n.kind);if !names.contains(&label) {names.push(label);}}names.truncate(ctx.budget.max_symbols_in_file_header);
 js_length(&file_section_header(&group.path,&names.join(", ")))+2+group.nodes.first().map_or(0,|n|n.language.to_string().len())+11
}
