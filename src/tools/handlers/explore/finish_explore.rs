//! Drop whole source sections to meet the hard ceiling; fit the epilogue only when uncapped and collect surviving proof.
use crate::tools::{search::js_length, explore::diagnostics::ExploreDiagnostics};
use super::{explore_prefix::ExplorePrefix, rendering::{RenderContext, RenderLedger, ExploreAllocation, ExploreAnswer, FileSection}, rank::RankedExplore, explore_summary::explore_summary, build_explore_epilogue::build_explore_epilogue, collect_explore_emission::collect_explore_emission, explore_fallback_notes::EXPLORE_FALLBACK_NOTES};

pub(crate) fn finish_explore(ctx: &RenderContext<'_>, ranked: &RankedExplore, allocation: &ExploreAllocation, mut ledger: RenderLedger, mut prefix: ExplorePrefix, focus_note: &str, indexed_files: usize, diag: &mut Option<ExploreDiagnostics>, node_listed: bool) -> Result<ExploreAnswer, String> {
    let ceiling = (ctx.budget.max_output_chars * 3 / 2).min(25_000);
    let allocated_chars = ledger.total_chars;
    prefix.lines[prefix.summary_index] = explore_summary(ctx.gather, ranked, &ledger.sections, focus_note);
    let mut text = assemble(&prefix.lines, &ledger.sections);
    let mut capped = js_length(&text) > ceiling;
    // The summary is rebuilt after each drop, so it never counts a file the hard cap removed.
    while js_length(&text) + (if capped { js_length(EXPLORE_FALLBACK_NOTES[2][0]) } else { 0 }) > ceiling && !ledger.sections.is_empty() {
        if let Some(section) = ledger.sections.pop() {
            if let Some(d) = diag { d.record_skip(&section.path, "hard-ceiling"); }
        }
        capped = true;
        prefix.lines[prefix.summary_index] = explore_summary(ctx.gather, ranked, &ledger.sections, focus_note);
        text = assemble(&prefix.lines, &ledger.sections);
    }
    if capped {
        let trimmed = !super::explore_trimmed_files::explore_trimmed_files(&ledger.sections).is_empty() || ledger.sections.iter().any(|s| s.clipped);
        let note = EXPLORE_FALLBACK_NOTES[2][usize::from(trimmed)];
        // Only metadata remains if the prefix itself overflowed. Never cut a source fence in half.
        if js_length(&text) + js_length(note) > ceiling {
            let mut kept = String::new();
            for line in text.split_inclusive('\n') {
                if js_length(&kept) + js_length(line) + js_length(note) > ceiling { break; }
                kept.push_str(line);
            }
            text = kept;
        }
        text.push_str(note);
    } else {
        let epilogue = build_explore_epilogue(ctx, ranked, allocation, &ledger.sections, ceiling.saturating_sub(js_length(&text)), indexed_files, node_listed)?;
        text.push_str(&epilogue);
    }
    let emission = collect_explore_emission(ctx.project, &ctx.gather.query, &ledger.sections, &text, ctx.numbered)?;
    if let Some(error) = ctx.project.graph().take_error() { return Err(error.to_string()); }
    if let Some(d) = diag {
        for section in &ledger.sections {
            d.record_render(&section.path, &section.mode, js_length(&section.body), section.clipped);
            d.record_dedup(&section.path, section.dedup_saved_chars, &section.covered);
        }
        d.finish(&text, allocated_chars, ceiling, ledger.sections.iter().filter(|s| !s.body.is_empty()).count());
    }
    Ok(ExploreAnswer { text, emission })
}

fn assemble(prefix: &[String], sections: &[FileSection]) -> String {
    let mut lines = prefix.to_vec();
    if sections.iter().any(|s| !s.covered.is_empty()) {
        if let Some(header) = lines.iter_mut().find(|line| line.starts_with("> The code below")) {
            header.push_str(" (Files marked **\"Already sent earlier in this conversation\"** are not repeated: their source came back on an earlier codegraph_explore call in THIS conversation and the file has not changed since, so that copy is exact and current — scroll back for it rather than re-fetching or Reading.)");
        }
    }
    if sections.iter().any(|s| s.mode == "stale-omitted") {
        if let Some(header) = lines.iter_mut().find(|line| line.starts_with("> The code below")) {
            header.push_str(" (Exception: files flagged \"⚠ changed on disk\" below drifted from the index after their last sync — their source is omitted rather than risk a mis-sliced block; Read those specific files.)");
        }
    }
    for section in sections {
        lines.extend([section.header.clone(), String::new()]);
        if !section.pointer.is_empty() { lines.extend([section.pointer.clone(), String::new()]); }
        if !section.body.is_empty() { lines.extend([format!("```{}", section.language), section.body.clone(), "```".into(), String::new()]); }
    }
    let stale = sections.iter().filter(|s| s.stale).map(|s| s.path.as_str()).collect::<Vec<_>>();
    if !stale.is_empty() {
        lines.push(format!("> ⚠ Changed on disk after the last index sync: {}. Line numbers referencing {} elsewhere in this response (flow steps, blast radius, symbol lists) may be shifted until that project's next sync re-indexes {}.", stale.join(", "), if stale.len() == 1 { "this file" } else { "these files" }, if stale.len() == 1 { "it" } else { "them" }));
    }
    lines.join("\n")
}
