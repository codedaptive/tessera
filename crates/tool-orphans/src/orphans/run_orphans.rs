//! `run_orphans`: one orphans call from its arguments to the answer text (fork index.ts `runOrphans`).

use super::orphans_completeness::orphans_completeness;
use super::{base_required, find_orphans, OrphansError, OrphansIo, OrphansStore};
use crate::freshness::{check_index_currency, currency_failure};
use crate::handlers::orphans::OrphansArgs;
use crate::render::{json_report, text_report};
use crate::report::OrphansOutput;
use std::path::Path;
use store::{FileReads, StoreError};
use tool_support::queries_shared::{changed_files, ref_exists, ChangeStatus};
use vcs::{Revision, Vcs};

/// The fork's `runOrphans`: checks in order base given, format, base ref known, merge base, diff, readable changed
/// lines of modified and renamed files, and index currency, each failure answered with its guidance text; then
/// `find_orphans`, its completeness (`orphans_completeness`), and the report as text, or as JSON with a closing
/// newline. A search that cannot run or a name the text-mention check cannot settle is guidance (`✗ <message>`) too. Only a failed store read is an `Err`.
/// `io` builds the file reads and search from the merge base (the pre-image is read there): it is called once, with
/// the trimmed merge-base id, after every check has passed, and never when one fails.
pub fn run_orphans<'a>(
    vcs: &dyn Vcs,
    store: &dyn OrphansStore,
    files: &dyn FileReads,
    io: &dyn Fn(&Revision) -> Box<dyn OrphansIo + 'a>,
    root: &Path,
    args: &OrphansArgs,
) -> Result<String, StoreError> {
    // `base_required` answers `None` only for a present, non-empty base, so the default is never taken.
    let base = match base_required(args.base.as_deref()) {
        Some(line) => return Ok(line.into()),
        None => args.base.as_deref().unwrap_or_default(),
    };
    let format = args.format.as_deref().unwrap_or("text");
    if format != "text" && format != "json" {
        return Ok(format!("✗ format must be text or json, got \"{format}\""));
    }
    // An unknown base may be caused by a shallow CI checkout.
    if !ref_exists(vcs, root, base) {
        return Ok(format!(
            "✗ base ref \"{base}\" is not in this checkout.\n  In CI, fetch enough history for the merge base: actions/checkout with `fetch-depth: 0`."
        ));
    }
    let merge_base = match vcs.common_ancestor(root, base) {
        Ok(Some(Revision(sha))) if !sha.trim().is_empty() => sha.trim().to_string(),
        _ => return Ok(format!("✗ \"{base}\" and HEAD have no merge base in {}", root.display())),
    };
    let Some(diff) = changed_files(vcs, root, Some(base)) else {
        return Ok(format!("✗ could not read a diff in {} — is this a git repository?", root.display()));
    };
    // Added files need no ranges; a modified or renamed file with unread ranges would be read as changed throughout.
    let unread = diff
        .files
        .iter()
        .any(|f| matches!(f.status, ChangeStatus::Modified | ChangeStatus::Renamed) && f.ranges_unread);
    if unread {
        return Ok("✗ git could not read the changed lines of the diff (a very large diff can exceed the buffer the read allows), so no added symbol was checked; narrow the diff and run again".into());
    }
    if let Some(stale) = currency_failure(&check_index_currency(files, root, &diff.files)?) {
        return Ok(stale);
    }
    let report = match find_orphans(store, &diff.files, io(&Revision(merge_base.clone())).as_ref()) {
        Ok(report) => report,
        Err(OrphansError::Store(err)) => return Err(err),
        Err(err) => return Ok(format!("✗ {err}")),
    };
    let completeness = orphans_completeness(&report, store, files)?;
    let out = OrphansOutput { basis: diff.basis, merge_base, report, completeness };
    Ok(if format == "json" { format!("{}\n", json_report(&out)) } else { text_report(&out) })
}
