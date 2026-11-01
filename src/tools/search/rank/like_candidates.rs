//! `like_candidates`: the fork's `searchNodesLike` (queries.ts:2224-2300), over the node catalog.

use super::candidate::Candidate;
use super::candidate_filters::CandidateFilters;
use super::node_catalog::NodeCatalog;
use super::sqlite_like::sqlite_like;

/// The substring search that runs when FTS finds nothing (camelCase parts: `signIn` finds `signInWithGoogle`).
///
/// First the fork's gate: a `text` of ASCII letters and digits only that is inside no lowercased distinct name and
/// no lowercased `[a-z0-9]` run of a qualified name can match nothing, so the answer is empty without a scan. Then
/// every node whose name or qualified name is `LIKE '%text%'` (or whose name is `LIKE 'text%'`), graded as the
/// fork's `CASE`: 1.0 when the name equals `text` (case-sensitive), 0.9 when it starts with it, 0.8 when it holds it,
/// 0.7 when only the qualified name does. LIKE folds ASCII case only and reads `%` and `_` in `text` as wildcards
/// (`sqlite_like`). Ordered by grade, then by the name's length in characters (SQLite's `length`), then row order;
/// `filters` apply before `offset` and `limit`.
pub fn like_candidates(
    catalog: &NodeCatalog,
    text: &str,
    filters: &CandidateFilters,
    limit: usize,
    offset: usize,
) -> Vec<Candidate> {
    if !text.is_empty() && text.bytes().all(|b| b.is_ascii_alphanumeric()) {
        let word = text.to_ascii_lowercase();
        if !catalog.lowered_names_joined.contains(&word)
            && !catalog.qualified_runs_joined.contains(&word)
        {
            return Vec::new();
        }
    }
    let starts_with = format!("{text}%");
    let contains = format!("%{text}%");
    let mut graded: Vec<(f64, usize, usize)> = Vec::new();
    for (at, row) in catalog.rows.iter().enumerate() {
        let name_contains = sqlite_like(&contains, &row.name);
        let qualified_contains = sqlite_like(&contains, &row.qualified_name);
        let name_starts = sqlite_like(&starts_with, &row.name);
        if !(name_contains || qualified_contains || name_starts) {
            continue;
        }
        if !filters.admits(row.kind, row.language, &row.name, &row.file_path) {
            continue;
        }
        let grade = if row.name == text {
            1.0
        } else if name_starts {
            0.9
        } else if name_contains {
            0.8
        } else {
            // A qualified-name match: the fork's `ELSE 0.5` is unreachable, since a row passing the WHERE matches
            // one of the arms above.
            0.7
        };
        graded.push((grade, row.name.chars().count(), at));
    }
    graded.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
    graded
        .into_iter()
        .skip(offset)
        .take(limit)
        .map(|(score, _, at)| Candidate {
            id: catalog.rows[at].id.clone(),
            score,
        })
        .collect()
}
