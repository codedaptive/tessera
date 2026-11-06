//! Plan adaptive admission and body funding before the independent source-order emission stage.
use super::super::rank::ExploreFileGroup;
use super::adaptive::{
    adaptive_eligible, emit_adaptive_source, rank_adaptive_bodies, select_adaptive_bodies,
};
use super::{AdaptiveSource, FileBudget, RenderContext};
use ::shared::NodeKind;
use crate::explore::source::source_line_cost;
use crate::explore::source::SourceView;
pub(crate) fn build_adaptive_source(
    ctx: &RenderContext<'_>,
    group: &ExploreFileGroup,
    view: &SourceView<'_>,
    raw: &SourceView<'_>,
    budget: &FileBudget,
) -> Option<AdaptiveSource> {
    let roles = adaptive_eligible(ctx, group, raw, budget)?;
    let mut symbols = group
        .nodes
        .iter()
        .filter(|n| n.start_line > 0 && n.kind != NodeKind::Export)
        .collect::<Vec<_>>();
    symbols.sort_by_key(|n| n.start_line);
    // Reserve a structure map of at least twelve signatures, or twice the header capacity, before funding bodies.
    let signature_limit = 12.max(ctx.budget.max_symbols_in_file_header * 2);
    let signature_reserve = symbols
        .iter()
        .take(signature_limit)
        .map(|n| source_line_cost(view, n.start_line))
        .sum::<usize>();
    let body_cap = budget
        .allowance
        .min(budget.funded)
        .saturating_sub(signature_reserve);
    let ranked = rank_adaptive_bodies(ctx, &roles, &symbols);
    let bodies = select_adaptive_bodies(ctx, view, &ranked, body_cap);
    Some(emit_adaptive_source(
        &group.path,
        view,
        &symbols,
        &bodies,
        signature_limit,
        ctx.numbered,
    ))
}
