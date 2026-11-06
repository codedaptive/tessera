//! `fts_tokens`: FTS5's `unicode61` tokenizer as the fork's `nodes_fts` uses it (fts5UnicodeTokenize in
//! fts5_tokenize.c, default options).

use super::fts_token::FtsToken;
use super::is_diacritic::is_diacritic;
use super::is_token_char::is_token_char;
use super::unicode61_fold::unicode61_fold;

/// The tokens FTS5 indexes for `text` in a column of the fork's `nodes_fts` (declared with no `tokenize=` option, so
/// unicode61 with `remove_diacritics 1`, categories `L* N* Co`, no `tokenchars` or `separators`), in order.
///
/// A token starts at a token character and runs while the characters are token characters or, past ASCII, one of
/// the combining diacritics `is_diacritic` names; every other character separates. So there is no camelCase split
/// (`getUserName` is `getusername`) and `_ . : / -` split (`snake_case` is two tokens). Each character is folded
/// (`unicode61_fold`); a diacritic that folds to nothing still extends the token's byte span. U+FFFE and U+FFFF are
/// read as U+FFFD, as SQLite's UTF-8 reader does. Tokens longer than FTS5's 32768-byte limit come back whole: FTS5
/// cuts them when it indexes or queries them, not when it tokenizes.
pub fn fts_tokens(text: &str) -> Vec<FtsToken> {
    let mut tokens = Vec::new();
    let mut chars = text.char_indices().peekable();
    loop {
        // Skip separators up to the first token character.
        let (start, first) = loop {
            match chars.next() {
                None => return tokens,
                Some((at, c)) if is_token_char(sqlite_code(c)) => break (at, c),
                Some(_) => {}
            }
        };
        let mut folded = String::new();
        push_folded(&mut folded, sqlite_code(first));
        let mut end = start + first.len_utf8();
        while let Some(&(at, c)) = chars.peek() {
            let code = sqlite_code(c);
            let inside = is_token_char(code) || (code >= 0x80 && is_diacritic(code));
            if !inside {
                break;
            }
            chars.next();
            push_folded(&mut folded, code);
            end = at + c.len_utf8();
        }
        tokens.push(FtsToken {
            text: folded,
            start,
            end,
        });
    }
}

/// The code point SQLite's READ_UTF8 yields for `c`: the noncharacters U+FFFE and U+FFFF become U+FFFD.
fn sqlite_code(c: char) -> u32 {
    let code = c as u32;
    if code & 0xFFFF_FFFE == 0xFFFE {
        0xFFFD
    } else {
        code
    }
}

/// Append `code` folded; a code point that folds to 0 (a combining diacritic) adds nothing. Every other value
/// `unicode61_fold` returns is a Unicode scalar value (the oracle's code-point sweep runs every table entry), so
/// the `char` conversion only filters the 0.
fn push_folded(out: &mut String, code: u32) {
    let folded = unicode61_fold(code);
    if let Some(c) = char::from_u32(folded).filter(|&c| c != '\0') {
        out.push(c);
    }
}
