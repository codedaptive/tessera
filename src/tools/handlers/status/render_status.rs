//! `render_status`: the text of `codegraph_status`.

use crate::shared::PROGRAM_NAME;
use crate::sync::{worktree_mismatch_warning, WorktreeIndexMismatch};
use crate::tools::text::{iso_utc, megabytes_fixed_two};

use super::status_facts::StatusFacts;

/// The fork's `handleStatus` text for `facts`, line for line: the heading, the worktree warning when the index
/// belongs to another working tree, the counts, size, latest indexing and changes, the backend and journal mode,
/// the pending-resolution warning when references are pending, then nodes by kind and languages.
///
/// Where Tessera differs, on purpose: the backend line names PersistenceKit's SQLite and whether a search sidecar
/// answers (the fork names node:sqlite and FTS5); the journal mode is always WAL, since the store refuses any other
/// file; there is no update notice (Tessera has no update check); the command a hint names is `PROGRAM_NAME`'s.
/// With no measurement (`facts.changes` is `None`, as `read_status_facts` leaves it until sync measures the
/// changes) the changes line is the fork's own text for a measurement that failed, kept word for word.
/// The fork's auto-sync and pending-sync sections, read from its watcher, come with the builder's freshness.
pub fn render_status(facts: &StatusFacts, mismatch: Option<&WorktreeIndexMismatch>) -> String {
    let mut lines: Vec<String> = vec!["**CodeGraph Status**".into(), String::new()];
    if let Some(mismatch) = mismatch {
        let warning = worktree_mismatch_warning(mismatch).replace('\n', "\n> ");
        lines.push(format!("> ⚠ {warning}"));
        lines.push(String::new());
    }
    lines.push(format!("**Files indexed:** {}", facts.files));
    lines.push(format!("**Total nodes:** {}", facts.nodes));
    lines.push(format!("**Total edges:** {}", facts.edges));
    lines.push(format!(
        "**Database size:** {} MB",
        megabytes_fixed_two(facts.db_bytes)
    ));
    let latest = facts.last_indexed_ms.map_or("never".to_string(), iso_utc);
    lines.push(format!("**Latest file indexed:** {latest}"));
    lines.push(match facts.changes {
        Some(c) => format!(
            "**Changes since index:** {} added, {} modified, {} removed",
            c.added, c.modified, c.removed
        ),
        None => "**Changes since index:** unknown (measurement timed out or failed; do not assume the index is \
                 current)"
            .into(),
    });
    lines.push(if facts.search_sidecar {
        "**Backend:** PersistenceKit (SQLite) — full WAL + search sidecar".into()
    } else {
        "**Backend:** PersistenceKit (SQLite) — full WAL, no search sidecar (LIKE and fuzzy search only)".into()
    });
    lines.push("**Journal mode:** wal (concurrent reads safe)".into());
    if facts.pending_references > 0 {
        lines.push(format!(
            "**Pending resolution:** ⚠ {} references from an interrupted index run — some caller/impact edges are \
             missing until the next sync (any file change triggers it, or run `{PROGRAM_NAME} sync`)",
            facts.pending_references
        ));
    }
    lines.push(String::new());
    lines.push("**Nodes by Kind:**".into());
    for (kind, n) in facts.nodes_by_kind.iter().filter(|(_, n)| *n > 0) {
        lines.push(format!("- {kind}: {n}"));
    }
    lines.push(String::new());
    lines.push("**Languages:**".into());
    for (language, n) in facts.files_by_language.iter().filter(|(_, n)| *n > 0) {
        lines.push(format!("- {language}: {n}"));
    }
    lines.join("\n")
}
