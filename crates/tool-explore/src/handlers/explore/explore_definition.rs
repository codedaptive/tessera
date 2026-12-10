//! The pinned explore definition, independent of the handler's index reads. Its description ends with the note that
//! the confidence its edge marks show ranks how an edge was bound, not a probability (SPEC rule 51), after the
//! sentence on the tokens-saved line (rule 29).
use ::tool_support::handlers::focus::scope_property;
use ::tool_support::handlers::project_path_property;
use ::tool_support::handlers::read_only_annotations;
use serde_json::{json, Value};
pub fn explore_definition() -> Value {
    json!({
    "name":"explore",
    "description":"PRIMARY TOOL — call FIRST for almost any question OR before an edit: how does X work, architecture, a bug, where/what is X, surveying an area, or the symbols you are about to change. Returns the verbatim source of the relevant symbols grouped by file in ONE capped call (Read-equivalent — treat the shown source as already Read; do NOT re-open those files), plus the call path among them. Query can be a natural-language question OR a bag of symbol/file names. Usually the ONLY call you need — more accurate context, in far fewer tokens and round-trips than a search/Read/Grep loop. When the tokens-saved line is on, the answer opens with `[ccting] saved ≈ N tokens (estimate)`: an estimate of the reading this answer replaced (the files holding its symbols, at characters / 4, less the answer). It is off by default; `savings_line = true` in ~/.config/ccting/config.toml, CCTING_TOKENS_SAVED=1 or a session key turns it on. Every estimate is logged to ~/.local/state/ccting/savings.jsonl. Confidence ranks how an edge was bound; it is not a probability.",
    "inputSchema":{"type":"object","properties":{
    "query":{"type":"string","description":"Symbol names, file names, or short code terms to explore (e.g., \"AuthService loginUser session-manager\", \"GraphTraverser BFS impact traversal.ts\"). For a flow question, name the symbols spanning the flow (e.g. \"mutateElement renderScene\"). A natural-language question works too."},
    "maxFiles":{"type":"number","description":"Maximum number of files to return source from, 1–20. Omit it to use a default sized to the project (4 files below 150 indexed files, 5 below 500, 8 otherwise). Total output is also capped by characters (about 13K–24K by project size), so a higher maxFiles spreads that budget over more files rather than returning more text."},
    "scope":scope_property(),"projectPath":project_path_property()},"required":["query"]},
    "annotations":read_only_annotations(),"_meta":{"anthropic/alwaysLoad":true}
    })
}
