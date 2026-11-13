//! Scala's exact-name candidate filter: which members a bare Scala call can reach (fork `name-matcher.ts:14578`).

mod scala_exact_name_filter;
pub(crate) use scala_exact_name_filter::scala_exact_name_filter;
