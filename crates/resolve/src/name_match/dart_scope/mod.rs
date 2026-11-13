//! Dart's exact-name candidate filter: which members a Dart reference can reach (fork `name-matcher.ts:14596-14602`).

mod dart_exact_name_filter;
pub(crate) use dart_exact_name_filter::dart_exact_name_filter;
