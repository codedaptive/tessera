//! Source-order assembly and header bias are measured from the selected cluster parts.
use super::{bare_section_text, ClusterPlan, ClusterRender, RenderContext};
use ::graph::graph::reader::GraphReader;
use crate::explore::dedup::merge_ranges;
use crate::explore::session::ExploreLineRange;
use crate::explore::source::bias_header_symbols;
use crate::explore::source::file_section_header;
use crate::explore::source::join_parts_with_named_gaps;
use crate::explore::source::symbols_not_in_ranges;
use crate::explore::source::ElidedSymbolRef;
use crate::explore::source::SourcePart;
use ::search::search::js_length;
pub(crate) fn assemble_cluster_parts(
    ctx: &RenderContext<'_>,
    plan: &ClusterPlan<'_>,
    selected: &[(usize, ClusterRender)],
    gap_budget: usize,
) -> (String, String, Vec<SourcePart>, Vec<ExploreLineRange>) {
    let mut parts = Vec::new();
    let mut covered = Vec::new();
    let mut symbols = Vec::new();
    for (i, render) in selected {
        parts.extend(render.parts.iter().cloned());
        covered.extend(render.covered.iter().copied());
        symbols.extend(plan.clusters[*i].symbols.iter().cloned());
    }
    let mut refs = Vec::new();
    for c in &plan.clusters {
        for m in &c.members {
            if !refs.iter().any(|r: &ElidedSymbolRef| r.name == m.name) {
                refs.push(ElidedSymbolRef {
                    name: m.name.clone(),
                    kind: m.kind.clone(),
                    start_line: m.start,
                });
            }
        }
    }
    let ranges = parts
        .iter()
        .map(|p| p.range)
        .chain(covered.iter().copied())
        .collect::<Vec<_>>();
    let elided = symbols_not_in_ranges(&refs, &ranges);
    let names = bias_header_symbols(&symbols, &elided, ctx.budget.max_symbols_in_file_header);
    let mut suffix = names.shown.join(", ");
    if names.omitted > 0 {
        suffix.push_str(&format!(", +{} more", names.omitted));
    }
    let header = file_section_header(&plan.path, &suffix);
    let bare = bare_section_text(&parts);
    let nodes = ctx.project.graph().nodes_by_file(&plan.path);
    let index = nodes
        .into_iter()
        .map(|n| ElidedSymbolRef {
            name: n.name,
            kind: n.kind.to_string(),
            start_line: n.start_line,
        })
        .collect::<Vec<_>>();
    let body = join_parts_with_named_gaps(
        &plan.path,
        &parts,
        &index,
        Some(gap_budget.saturating_sub(js_length(&bare))),
    );
    (header, body, parts, merge_ranges(&covered))
}
