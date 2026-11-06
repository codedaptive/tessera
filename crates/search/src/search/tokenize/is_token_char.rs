//! `is_token_char`: whether FTS5's `unicode61` tokenizer, as the fork's table declares it, keeps a code point in a
//! token.

use super::unicode61_category::unicode61_category;

/// The categories that are token characters under unicode61's default `categories 'L* N* Co'`, by the numbers
/// `unicode61_category` returns: L* is 5 to 9 and 30, N* 13 to 15, Co 31. Category 0 is on too: SQLite's category
/// parser sets it for any `categories` value (sqlite3Fts5UnicodeCatParse), so uncovered code points are token
/// characters.
const TOKEN_CATEGORIES: [bool; 32] = {
    let mut on = [false; 32];
    let mut i = 0;
    let cats = [0, 5, 6, 7, 8, 9, 30, 13, 14, 15, 31];
    while i < cats.len() {
        on[cats[i]] = true;
        i += 1;
    }
    on
};

/// True when `code` is a token character for the fork's `nodes_fts` (unicode61 with no options: no `tokenchars`,
/// no `separators`). U+0000 never is (sqlite3Fts5UnicodeAscii clears it). In ASCII that leaves the letters and
/// digits, so `_ . : / -` all split words.
pub(super) fn is_token_char(code: u32) -> bool {
    code != 0 && TOKEN_CATEGORIES[unicode61_category(code)]
}
