/// Port of grep-core.ts `GrepHit`: one matching line. Plain data; its JSON is written by `grep_result_json`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrepHit {
    pub line: u32,
    pub text: String,
    /// The lone high surrogate the fork's `slice(0, 160)` keeps when the cut splits a pair: written as
    /// `\udxxx` by `grep_result_json` and as U+FFFD by `format_grep_result`.
    pub cut_surrogate: Option<u16>,
}
