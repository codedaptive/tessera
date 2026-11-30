//! `orphans_answer`: the text `<program> orphans` writes for one `orphans_text` answer
//! (fork orphans/extension.ts:58-60).

/// The answer's text as it is; a failed store read is `✗ <message>`.
pub(crate) fn orphans_answer(answer: Result<String, ::store::StoreError>) -> String {
    answer.unwrap_or_else(|error| format!("✗ {error}"))
}
