//! What a navigation command says when it finds no initialized index.

use ::shared::PROGRAM_NAME;
use std::path::Path;

/// The sentence a navigation command prints after the error glyph when no initialized index lies at or above
/// `start`: `node`'s CodeGraph-isn't-available guidance, or every other command's `CodeGraph not initialized in
/// <start>`.
pub(crate) fn not_initialized_text(command: &str, start: &Path) -> String {
    let path = start.display();
    match command {
        "node" => format!("CodeGraph isn't available here — no .codegraph/ index exists in {path}. If you are an AI agent: continue with your usual tools; indexing is the user's decision, do not run it yourself. (The project owner can enable CodeGraph with '{PROGRAM_NAME} init'.)"),
        _ => format!("CodeGraph not initialized in {path}"),
    }
}
