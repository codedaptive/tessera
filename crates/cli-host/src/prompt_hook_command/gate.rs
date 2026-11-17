//! `Gate`: what the prompt hook's gate passes on for a prompt worth front-loading.

/// What the gate decided about a prompt worth front-loading, for `front_load`: the prompt, whether it has a
/// structural keyword, and, without one, its code-shaped tokens and prose words (the fork's `proseWords`).
pub(super) struct Gate {
    pub(super) prompt: String,
    pub(super) keyworded: bool,
    pub(super) code_tokens: Vec<String>,
    pub(super) prose_words: Vec<String>,
}
