//! cobol.ts:193-194: the level numbers that always open at top level.

/// Levels 01, 66 and 77 start a new top-level item whatever came before.
pub(crate) fn is_top_level(level: i64) -> bool {
    matches!(level, 1 | 66 | 77)
}
