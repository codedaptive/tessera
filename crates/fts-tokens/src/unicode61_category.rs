//! `unicode61_category`: the Unicode general category FTS5's `unicode61` tokenizer gives a code point
//! (sqlite3Fts5UnicodeCategory in fts5_unicode2.c).

use super::unicode61_category_data::UNICODE61_CATEGORY_DATA;
use super::unicode61_category_map::UNICODE61_CATEGORY_MAP;

/// SQLite's `aFts5UnicodeBlock`: for plane `p`, the runs of `UNICODE61_CATEGORY_MAP` from index `BLOCK[p]` up to
/// `BLOCK[p + 1]`. Planes 3 to 13 hold no runs.
const UNICODE61_CATEGORY_BLOCK: [u16; 17] = [
    0, 1471, 1753, 1760, 1760, 1760, 1760, 1760, 1760, 1760, 1760, 1760, 1760, 1760, 1760, 1763,
    1765,
];

/// The category number SQLite's tables give `code`: 1 Cc, 2 Cf, 3 Cn, 4 Cs, 5 Ll, 6 Lm, 7 Lo, 8 Lt, 9 Lu,
/// 10 Mc, 11 Me, 12 Mn, 13 Nd, 14 Nl, 15 No, 16 Pc, 17 Pd, 18 Pe, 19 Pf, 20 Pi, 21 Po, 22 Ps, 23 Sc, 24 Sk, 25 Sm,
/// 26 So, 27 Zl, 28 Zp, 29 Zs, 31 Co. 0 for a code point the tables do not cover (a gap between runs, planes 3 to
/// 13 entirely, and everything from U+100000): the tokenizer treats category 0 as a token character, so those
/// code points join words.
pub(super) fn unicode61_category(code: u32) -> usize {
    if code >= 1 << 20 {
        return 0;
    }
    let plane = (code >> 16) as usize;
    let mut lo = UNICODE61_CATEGORY_BLOCK[plane] as usize;
    let mut hi = UNICODE61_CATEGORY_BLOCK[plane + 1] as usize;
    let key = code & 0xFFFF;
    // The last run starting at or below `key`, as SQLite's binary search finds it.
    let mut found: Option<usize> = None;
    while hi > lo {
        let test = (hi + lo) / 2;
        if key >= u32::from(UNICODE61_CATEGORY_MAP[test]) {
            found = Some(test);
            lo = test + 1;
        } else {
            hi = test;
        }
    }
    let Some(run) = found else {
        return 0;
    };
    let start = u32::from(UNICODE61_CATEGORY_MAP[run]);
    let data = UNICODE61_CATEGORY_DATA[run];
    if key >= start + u32::from(data >> 5) {
        return 0;
    }
    let category = (data & 0x1F) as usize;
    if category != 30 {
        return category;
    }
    // 30 marks a run where upper and lower case letters alternate, upper first.
    if (key - start) & 1 == 1 {
        5
    } else {
        9
    }
}
