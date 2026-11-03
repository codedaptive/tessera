//! Call-local explore assembly with a typed, trusted decision for follow-up text, never a wire capability key.
use crate::server::projects::ProjectHandle;
use crate::tools::{project::IndexedProject, graph::reader::GraphReader, handlers::{focus::{focus_prefixes_of_call, nothing_in_focus_text, SESSION_FOCUS_ARG}}, search::js_length, explore::{diagnostics::{ExploreDiagnostics, get_explore_output_budget}, session::{ExploreProjectState, ExploreEmission, explore_project_key}}};
use serde_json::{Map, Value};
use super::{gather::{ExploreGather, gather_explore}, flow::{resolve_named_flow, build_flow_narrative}, rank::{RankedExplore, rank_explore_files}, rendering::{RenderContext, ExploreAnswer, ExploreAllocation, ExploreAllocationCandidate, allocate_explore_budget, render_explore_files}, build_explore_miss::build_explore_miss, build_explore_prefix::build_explore_prefix, explore_summary::explore_summary, explore_pointer_line::explore_pointer_line, explore_fallback_notes::EXPLORE_FALLBACK_NOTES, finish_explore::finish_explore};

pub(crate) fn build_explore_with_capabilities(project: &IndexedProject, raw_query: &str, args: &Map<String, Value>, prior: Option<&ExploreProjectState>, node_listed: bool) -> Result<ExploreAnswer, String> {
    let indexed_files = project.graph().all_files().len();
    if let Some(error) = project.graph().take_error() { return Err(error.to_string()); }
    let budget = get_explore_output_budget(indexed_files);
    let limits = super::resolve_explore_file_limits::resolve_explore_file_limits(args, budget.default_max_files)?;
    let prefixes = focus_prefixes_of_call(project, args, true);
    let mut gather = gather_explore(project, raw_query, limits.pin_cap, prefixes.as_deref())?;
    let root = project.root().to_string_lossy();
    let key = explore_project_key(&root);
    let prior = prior.filter(|p| key.is_some() && explore_project_key(&p.project_root) == key);
    let mut diag = super::start_explore_diagnostics::start_explore_diagnostics(std::env::var("CODEGRAPH_EXPLORE_DEBUG").ok().as_deref(), &gather.query, &root, budget, &limits, indexed_files, prior);
    if let Some(error) = project.graph().take_error() { return Err(error.to_string()); }
    if gather.subgraph.nodes().is_empty() && gather.pinned.is_empty() {
        return empty_answer(project, &gather, args, prefixes.as_deref(), &mut diag);
    }
    let mut flow = resolve_named_flow(project, &gather.match_query, prefixes.as_deref())?;
    let flow_text = build_flow_narrative(project, &mut flow, prefixes.as_deref(), node_listed)?;
    let ranked = rank_explore_files(project, &mut gather, &flow, prefixes.as_deref())?;
    let ctx = RenderContext {
        project, gather: &gather, flow: &flow, budget, max_files: limits.pin_cap, prior,
        numbered: std::env::var("CODEGRAPH_EXPLORE_LINENUMS").ok().as_deref() != Some("0"),
        dedup: std::env::var("CODEGRAPH_EXPLORE_DEDUP").ok().as_deref() != Some("0") && prior.is_some_and(|p| !p.calls.is_empty()),
        adaptive: !matches!(std::env::var("CODEGRAPH_ADAPTIVE_EXPLORE").ok().as_deref(), Some("0" | "false")),
    };
    let allocation = allocate_explore_budget(&ranked.files.iter().map(|f| ExploreAllocationCandidate {
        path: f.path.clone(), score: f.meta.score, worth: if f.meta.pinned { 1.0 } else { f.meta.penalty },
        spine: f.meta.spine || f.nodes.iter().any(|n| gather.exact_ids.contains(&n.id)) || gather.anchor_spans.contains_key(&f.path),
        pinned: f.meta.pinned, named: f.meta.named,
    }).collect::<Vec<_>>(), budget, limits.allocation_cap);
    if let Some(d) = &mut diag { observe_selection(d, &ranked, &allocation); }
    let focus_note = focus_note(args, prefixes.as_deref(), gather.focus_dropped);
    let prefix = build_explore_prefix(&ctx, prefixes.as_deref(), &flow_text)?;
    let summary_reserve = js_length(&explore_summary(&gather, &ranked, &[], &focus_note))
        + if gather.pinned.is_empty() { 0 } else { js_length(&format!(" {} files pinned from the query.", gather.pinned.len())) };
    let cliff_floor = ranked.files.iter().filter(|f| allocation.cliffed.contains(&f.path)).take(10).map(|f| js_length(&explore_pointer_line(f)) + 1).sum::<usize>()
        + if allocation.cliffed.is_empty() { 0 } else { js_length("**Not shown above — explore these names for their source**") + 2 };
    let epilogue_floor = js_length(EXPLORE_FALLBACK_NOTES[0][0]).max(js_length(EXPLORE_FALLBACK_NOTES[0][1])) + 2 + cliff_floor + summary_reserve;
    let ceiling = (budget.max_output_chars * 3 / 2).min(25_000).saturating_sub(epilogue_floor);
    let ledger = render_explore_files(&ctx, &ranked.files, &allocation, js_length(&prefix.lines.join("\n")), ceiling, &mut diag)?;
    finish_explore(&ctx, &ranked, &allocation, ledger, prefix, &focus_note, indexed_files, &mut diag, node_listed)
}

fn empty_answer(project: &IndexedProject, gather: &ExploreGather, args: &Map<String, Value>, prefixes: Option<&[String]>, diag: &mut Option<ExploreDiagnostics>) -> Result<ExploreAnswer, String> {
    let text = if gather.focus_dropped { nothing_in_focus_text(args, prefixes.unwrap_or(&[])) } else { build_explore_miss(project, gather)? };
    if let Some(error) = project.graph().take_error() { return Err(error.to_string()); }
    if let Some(d) = diag { d.finish_empty(if gather.focus_dropped { "no results inside session focus" } else { "no relevant code found — empty subgraph" }); }
    Ok(ExploreAnswer { emission: ExploreEmission { project_root: project.root().to_string_lossy().into_owned(), query: gather.query.clone(), files: Vec::new(), source_bytes: 0, response_bytes: u64::try_from(js_length(&text)).map_err(|e| e.to_string())? }, text })
}

fn observe_selection(d: &mut ExploreDiagnostics, ranked: &RankedExplore, allocation: &ExploreAllocation) {
    d.set_low_value_filtered(ranked.grouped, ranked.past_low_value);
    d.set_score_floor(ranked.score_floor, ranked.past_floor);
    d.set_relevance_gate(ranked.max_graph, ranked.max_graph * 0.06, ranked.gate_applied, ranked.files.len());
    for f in &ranked.files {
        let mut meta = f.meta.clone();
        let mut kinds: Vec<(String, usize)> = Vec::new();
        for node in &f.nodes {
            let kind = node.kind.to_string();
            match kinds.iter_mut().find(|(k, _)| *k == kind) {
                Some((_, count)) => *count += 1,
                None => kinds.push((kind, 1)),
            }
        }
        kinds.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        meta.kinds = kinds.iter().map(|(kind, count)| format!("{kind}:{count}")).collect::<Vec<_>>().join(" ");
        d.note_candidate(&f.path, meta);
    }
    d.set_allocation(&allocation.allowances, &allocation.cliffed, allocation.cliff_at, allocation.pool);
}

fn focus_note(args: &Map<String, Value>, prefixes: Option<&[String]>, dropped: bool) -> String {
    let Some(prefixes) = prefixes.filter(|_| dropped) else { return String::new(); };
    let dirs = if prefixes.is_empty() { args.get(SESSION_FOCUS_ARG).and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>().join(", ") } else { prefixes.join(", ") };
    format!(" Results outside this session's focus ({dirs}) are left out; pass scope: \"repo\" to include them.")
}
