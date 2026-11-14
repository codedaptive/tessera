//! Dart's exact-name candidate filter: which members a Dart reference can reach (fork `name-matcher.ts:14596-14602`):
//! a receiver-less bare call reaches only the members and type values of the hierarchy around it, and no reference
//! reaches a named constructor by its name alone.

mod dart_exact_name_filter;
mod dart_head;
mod dart_head_of;
mod dart_hierarchy_at;
mod dart_memo;
mod dart_memo_clear;
mod dart_member_depth;
mod dart_supertypes_of;
mod dart_type_kinds;
mod is_dart_constructor;
mod is_dart_member;
mod is_dart_type_value;
mod is_receiver_less_dart_call;
pub(crate) use dart_exact_name_filter::dart_exact_name_filter;
pub(crate) use dart_memo::DartMemo;
#[cfg(test)]
mod dart_exact_name_filter_tests;
#[cfg(test)]
mod dart_head_of_tests;
#[cfg(test)]
mod dart_hierarchy_at_tests;
#[cfg(test)]
mod dart_member_depth_tests;
#[cfg(test)]
mod dart_supertypes_of_tests;
#[cfg(test)]
mod is_dart_constructor_tests;
#[cfg(test)]
mod is_dart_member_tests;
#[cfg(test)]
mod is_dart_type_value_tests;
#[cfg(test)]
mod is_receiver_less_dart_call_tests;
