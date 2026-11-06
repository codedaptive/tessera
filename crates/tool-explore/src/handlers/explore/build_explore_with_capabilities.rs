//! Call-local explore assembly with a typed, trusted decision for follow-up text, never a wire capability key.
use super::{
    build_explore_empty_answer,
    build_explore_prefix::build_explore_prefix,
    explore_allocation_candidates, explore_epilogue_reserve, explore_focus_note,
    finish_explore::finish_explore,
    flow::{build_flow_narrative, resolve_named_flow},
    gather::gather_explore,
    observe_explore_selection,
    rank::rank_explore_files,
    rendering::{allocate_explore_budget, render_explore_files, ExploreAnswer, RenderContext},
};
use ::server_core::projects::ProjectHandle;
use crate::explore::dedup::explore_dedup_enabled;
use crate::explore::diagnostics::get_explore_output_budget;
use crate::explore::session::explore_project_key;
use crate::explore::session::ExploreProjectState;
use ::graph::graph::reader::GraphReader;
use ::tool_support::handlers::focus::focus_prefixes_of_call;
use ::tool_support::project::IndexedProject;
use ::search::search::js_length;
use serde_json::{Map, Value};

pub(crate) fn build_explore_with_capabilities(
    project: &IndexedProject,
    raw_query: &str,
    args: &Map<String, Value>,
    prior: Option<&ExploreProjectState>,
    node_listed: bool,
) -> Result<ExploreAnswer, String> {
    let indexed_files = project.graph().all_files().len();
    if let Some(error) = project.graph().take_error() {
        return Err(error.to_string());
    }
    let budget = get_explore_output_budget(indexed_files);
    let limits = super::resolve_explore_file_limits::resolve_explore_file_limits(
        args,
        budget.default_max_files,
    )?;
    let prefixes = focus_prefixes_of_call(project, args, true);
    let mut gather = gather_explore(project, raw_query, limits.pin_cap, prefixes.as_deref())?;
    let root = project.root().to_string_lossy();
    let key = explore_project_key(&root);
    let prior = prior.filter(|p| key.is_some() && explore_project_key(&p.project_root) == key);
    let mut diag = super::start_explore_diagnostics::start_explore_diagnostics(
        std::env::var("CODEGRAPH_EXPLORE_DEBUG").ok().as_deref(),
        &gather.query,
        &root,
        budget,
        &limits,
        indexed_files,
        prior,
    );
    if let Some(error) = project.graph().take_error() {
        return Err(error.to_string());
    }
    if gather.subgraph.nodes().is_empty() && gather.pinned.is_empty() {
        return build_explore_empty_answer(project, &gather, args, prefixes.as_deref(), &mut diag);
    }
    let mut flow = resolve_named_flow(project, &gather.match_query, prefixes.as_deref())?;
    let flow_text = build_flow_narrative(project, &mut flow, prefixes.as_deref(), node_listed)?;
    let ranked = rank_explore_files(project, &mut gather, &flow, prefixes.as_deref())?;
    let ctx = RenderContext {
        project,
        gather: &gather,
        flow: &flow,
        budget,
        max_files: limits.pin_cap,
        prior,
        numbered: std::env::var("CODEGRAPH_EXPLORE_LINENUMS").ok().as_deref() != Some("0"),
        dedup: explore_dedup_enabled(std::env::var("CODEGRAPH_EXPLORE_DEDUP").ok().as_deref())
            && prior.is_some_and(|p| !p.calls.is_empty()),
        adaptive: !matches!(
            std::env::var("CODEGRAPH_ADAPTIVE_EXPLORE").ok().as_deref(),
            Some("0" | "false")
        ),
    };
    let allocation = allocate_explore_budget(
        &explore_allocation_candidates(&ranked, &gather),
        budget,
        limits.allocation_cap,
    );
    if let Some(d) = &mut diag {
        observe_explore_selection(d, &ranked, &allocation);
    }
    let focus_note = explore_focus_note(args, prefixes.as_deref(), gather.focus_dropped);
    let prefix = build_explore_prefix(&ctx, prefixes.as_deref(), &flow_text)?;
    let epilogue_floor = explore_epilogue_reserve(&gather, &ranked, &allocation, &focus_note);
    let ceiling = (budget.max_output_chars * 3 / 2)
        .min(25_000)
        .saturating_sub(epilogue_floor);
    let ledger = render_explore_files(
        &ctx,
        &ranked.files,
        &allocation,
        js_length(&prefix.lines.join("\n")),
        ceiling,
        &mut diag,
    )?;
    finish_explore(
        &ctx,
        &ranked,
        &allocation,
        ledger,
        prefix,
        &focus_note,
        indexed_files,
        &mut diag,
        node_listed,
    )
}
