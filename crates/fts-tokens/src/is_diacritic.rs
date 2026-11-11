//! `is_diacritic`: the combining marks FTS5's `unicode61` tokenizer lets continue a token
//! (sqlite3Fts5UnicodeIsdiacritic in fts5_unicode2.c).

/// True for the combining diacritics U+0300 to U+0331 that SQLite's two bit masks select. Such a mark is not a token
/// character (its category is Mn), but inside a token it is kept, and folding then drops it, so `e` + U+0301 reads
/// as `e`. It never starts a token.
pub(super) fn is_diacritic(code: u32) -> bool {
    const MASK0: u32 = 0x0802_9FDF;
    const MASK1: u32 = 0x0003_61F8;
    if !(768..=817).contains(&code) {
        return false;
    }
    if code < 768 + 32 {
        MASK0 & (1 << (code - 768)) != 0
    } else {
        MASK1 & (1 << (code - 768 - 32)) != 0
    }
}
