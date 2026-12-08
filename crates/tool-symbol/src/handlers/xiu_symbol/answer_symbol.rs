//! `answer_symbol`: Xiu's A1 answer, one symbol's place, byte span, file hash and source.

use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::{FreshSync, ToolResult};
use ::tool_support::handlers::error_result;
use ::tool_support::handlers::symbols::SymbolMatches;
use ::tool_support::handlers::xiu::{
    answer_of, behind, bytes_hash, candidates_json, catch_up, file_stale, id_file, indexes_path,
    not_found, symbol_lookup, SymbolAnswer, SymbolId, NOT_INDEXED,
};
use ::tool_support::project::IndexedProject;
use serde_json::{json, Map, Value};
use std::path::PathBuf;

/// Answers the `symbol` argument, an id or a name (`id_file`, `symbol_lookup`, server spec rule 34), always as JSON
/// (rule 32). An id naming a file on disk that has no record and that Tessera does not index (`indexes_path`)
/// answers `not_indexed` with the file's disk hash, never stale and never caught up (rule 35). Otherwise, when
/// `fresh_sync` is lent, the root is caught up once and the lookup runs again if a matched node's file is stale or
/// gone, or the id's file is stale, has no record yet or is gone (rules 35, 36); a name matching nothing is never
/// caught up. Nodes whose file is not on disk are dropped. One match answers its JSON, with source when its file is
/// fresh; a file still stale answers `stale: true` with its disk hash and no lines, bytes or source (rule 36).
/// Several matches answer their candidates without source, so the caller picks one by id. None left: an id whose
/// file is on disk and still stale answers `stale: true` with its disk hash and nothing positional; anything else is
/// the `not_found` miss. Only a missing, non-string or empty `symbol` is an error.
pub fn answer_symbol(
    project: &IndexedProject,
    args: &Map<String, Value>,
    fresh_sync: Option<&dyn FreshSync>,
) -> ToolResult {
    let Some(query) = args
        .get("symbol")
        .and_then(Value::as_str)
        .filter(|query| !query.is_empty())
    else {
        return error_result("symbol must be a non-empty string");
    };
    let id_file = id_file(project, query);
    if let Some(answer) = not_indexed(project, query, id_file.as_ref()) {
        return ToolResult::text(answer.to_string());
    }
    let id = id_file.as_ref().map(|(id, _)| id);
    let mut matches = symbol_lookup(project, query, id);
    if let Some(fresh_sync) = fresh_sync {
        if behind(project, &matches.nodes, id_file.as_ref()) {
            catch_up(project, fresh_sync);
            matches = symbol_lookup(project, query, id);
        }
    }
    let answers: Vec<SymbolAnswer> = matches
        .nodes
        .iter()
        .filter_map(|node| answer_of(project, node, true))
        .collect();
    let answer = match answers.as_slice() {
        [] => unanswered(project, query, id_file.as_ref(), &matches),
        [answer] => answer.to_json(),
        _ => candidates_json(&answers),
    };
    ToolResult::text(answer.to_string())
}

/// The rule 35 answer for an id whose file is on disk with no record and is rejected by `indexes_path`: the id, the
/// file, its disk hash and the not-indexed words. A file that cannot be read has no hash and answers the
/// `not_found` miss. None for any other query, which goes on to the lookup.
fn not_indexed(
    project: &IndexedProject,
    query: &str,
    id_file: Option<&(SymbolId, Option<PathBuf>)>,
) -> Option<Value> {
    let (id, Some(path)) = id_file? else {
        return None;
    };
    let recorded = matches!(project.graph().store().file_by_path(&id.file), Ok(Some(_)));
    if recorded || indexes_path(project.root(), &id.file) {
        return None;
    }
    Some(match std::fs::read(path) {
        Ok(bytes) => {
            json!({"id": query, "file": id.file, "hash": bytes_hash(&bytes), "not_indexed": NOT_INDEXED})
        }
        Err(_) => not_found(query, ""),
    })
}

/// The answer when no node is left: for an id whose file is on disk and still stale, the id, file, disk hash and
/// `stale: true` (rule 36: no lines, bytes or source); otherwise the `not_found` miss with the name lookup's note.
fn unanswered(
    project: &IndexedProject,
    query: &str,
    id_file: Option<&(SymbolId, Option<PathBuf>)>,
    matches: &SymbolMatches,
) -> Value {
    if let Some((id, Some(path))) = id_file {
        if file_stale(project, &id.file, path) {
            if let Ok(bytes) = std::fs::read(path) {
                return json!({"id": query, "file": id.file, "hash": bytes_hash(&bytes), "stale": true});
            }
        }
    }
    not_found(query, &matches.note)
}
