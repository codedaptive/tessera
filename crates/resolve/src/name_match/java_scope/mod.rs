//! Java's exact-name candidate filter: which methods a bare Java call can reach (fork `name-matcher.ts:14591`).

mod java_exact_name_filter;
pub(crate) use java_exact_name_filter::java_exact_name_filter;
