//! `mark_shadowed_matches`: tells a source's own `matches!` apart from std's.

use super::{RustToken, TokenKind};

/// When `tokens` hold `macro_rules! matches`, marks the name of every `matches!` invocation `ShadowedMacro`: the
/// source's own macro, whose arguments are all code, not std's scrutinee-pattern-guard. Works on tokens, so a
/// definition written in a comment or a string changes nothing.
pub(crate) fn mark_shadowed_matches(source: &str, tokens: &mut [RustToken]) {
    let text = |token: &RustToken| &source[token.start..token.end];
    let defines = tokens.windows(3).any(|window| {
        text(&window[0]) == "macro_rules"
            && text(&window[1]) == "!"
            && text(&window[2]) == "matches"
    });
    if !defines {
        return;
    }
    for at in 1..tokens.len() {
        let invoked = text(&tokens[at]) == "!" && text(&tokens[at - 1]) == "matches";
        if invoked && tokens[at - 1].kind == TokenKind::Ident {
            tokens[at - 1].kind = TokenKind::ShadowedMacro;
        }
    }
}
