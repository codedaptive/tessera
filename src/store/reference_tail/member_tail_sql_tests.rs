//! `MEMBER_TAIL_SQL`: the exact text the fork's `reference-tail.ts` exports, which the schema and the v16 migration
//! must spell identically for SQLite to use the index.

use super::MEMBER_TAIL_SQL;

#[test]
fn the_member_tail_expression_is_the_forks_text() {
    assert_eq!(
        MEMBER_TAIL_SQL,
        "substr(reference_name, length(rtrim(reference_name, replace(reference_name, '.', ''))) + 1)"
    );
}
