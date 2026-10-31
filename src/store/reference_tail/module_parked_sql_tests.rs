//! `MODULE_PARKED_SQL`: the exact text the fork's `reference-tail.ts` exports, the partial `WHERE` of the schema's
//! and the v15/v16 migrations' module indexes.

use super::MODULE_PARKED_SQL;

#[test]
fn the_module_parked_predicate_is_the_forks_text() {
    assert_eq!(
        MODULE_PARKED_SQL,
        "status = 'failed' AND name_tail GLOB 'module:*'"
    );
}
