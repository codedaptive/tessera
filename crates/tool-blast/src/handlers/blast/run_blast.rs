//! `run_blast`: one blast call from checked inputs to the answer text.

use super::{resolve_depth, BlastArgs};
use crate::blast::{blast_radius, BlastStore};
use crate::focus::split_report_by_focus;
use crate::render::{json_report, markdown_report, text_report};
use ::tool_support::queries_shared::{changed_files, ref_exists};
use std::path::Path;
use store::StoreError;
use vcs::Vcs;

/// The fork's `runBlast` with `blastToolHandler`'s text choice (blast/index.ts): checks in order format, depth, base
/// ref and diff, each failure answered with its guidance text; then the walk, the focus split when the session has
/// a focus, and the report in the asked format. Only a failed store read is an `Err`.
pub fn run_blast(
    vcs: &dyn Vcs,
    store: &dyn BlastStore,
    root: &Path,
    args: &BlastArgs,
) -> Result<String, StoreError> {
    let format = match args.format.as_deref() {
        None => "text",
        Some(format @ ("text" | "markdown" | "json")) => format,
        Some(raw) => return Ok(format!("✗ --format must be text, markdown or json, got \"{raw}\"")),
    };
    let depth = match resolve_depth(args.depth.as_ref()) {
        Ok(depth) => depth,
        Err(guidance) => return Ok(guidance),
    };
    // An unknown base may be caused by a shallow CI checkout.
    if let Some(base) = args.base.as_deref().filter(|base| !ref_exists(vcs, root, base)) {
        return Ok(format!(
            "✗ base ref \"{base}\" is not in this checkout.\n  In CI, fetch enough history for the merge base: actions/checkout with `fetch-depth: 0`."
        ));
    }
    let Some(diff) = changed_files(vcs, root, args.base.as_deref()) else {
        return Ok(format!("✗ could not read a diff in {} — is this a git repository?", root.display()));
    };
    let whole = blast_radius(store, diff.files, &diff.basis, depth, args.strict)?;
    let report = match &args.focus {
        Some(focus) => split_report_by_focus(whole, focus.prefixes.as_deref(), &focus.dirs),
        None => whole,
    };
    // Text and markdown already end in a newline; json gets one.
    Ok(match format {
        "json" => format!("{}\n", json_report(&report)),
        "markdown" => markdown_report(&report),
        _ => text_report(&report),
    })
}
