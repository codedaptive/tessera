//! `MEMBER_TAIL_SQL`: the SQL expression for a module-parked reference's member.

/// SQL for the tail a reference parked under its module (`module:*`) has by its own name: what follows the name's
/// last dot (`store.get` gives `get`), or the whole name. `idx_unresolved_failed_module_member` indexes this
/// expression, and SQLite uses an expression index only for a query that spells the expression exactly so. The
/// schema text and the v16 migration both spell it like this.
pub const MEMBER_TAIL_SQL: &str =
    "substr(reference_name, length(rtrim(reference_name, replace(reference_name, '.', ''))) + 1)";
