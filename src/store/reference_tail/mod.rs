//! The tails a failed unresolved reference is parked under (`unresolved_refs.name_tail`), as CodeGraph's
//! `src/db/reference-tail.ts` computes them, and the SQL fragments its indexes spell. The migrations that rewrite
//! old tails (v12 to v14) and the v16 index use them.

mod member_tail_sql;
mod module_parked_sql;
mod module_tail;
mod path_stem;
mod reference_name_tail;

pub use member_tail_sql::MEMBER_TAIL_SQL;
pub use module_parked_sql::MODULE_PARKED_SQL;
pub use module_tail::module_tail;
pub use reference_name_tail::reference_name_tail;

#[cfg(test)]
mod member_tail_sql_tests;
#[cfg(test)]
mod module_parked_sql_tests;
#[cfg(test)]
mod module_tail_tests;
#[cfg(test)]
mod path_stem_tests;
#[cfg(test)]
mod reference_name_tail_tests;
