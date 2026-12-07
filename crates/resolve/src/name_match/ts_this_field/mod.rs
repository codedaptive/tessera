//! TypeScript and JavaScript calls on a field of the caller's own class, `this.<field>.<method>()` (fork
//! `name-matcher.ts:24961-24974`, `matchTsThisFieldCall` :30821-30881): the reference's name split into field and
//! method (`ts_this_field_parts`), the field's type read off the class body (`ts_class_lines`, `ts_field_on_line`,
//! `is_ts_token_char`, `TsFieldLine`, `ts_field_declaration`, a wrapper's or an injector's call vouched by
//! `ts_call_ends_statement`, `ts_wrapper_returns_argument`, `ts_class_methods`, `ts_returns_its_argument`,
//! `TsInjector`, `ts_injects_instance` and `ts_declaration_head`) or a base's up the classes it extends
//! (`ts_field_line_through_bases`, `ts_field_through_bases`, `TsFieldRead`, `ts_named_class`), each class's lines, field declarations and named classes kept in `TsFieldMemo`, and the
//! method looked up from the declaring class's file (`ts_field_call`): on the type that file imports, declares or
//! names (`ts_known_type_call`, `ts_type_declared_in`, `ts_named_type`, `TsNamed`) or up its supertypes
//! (`ts_own_method`, `ts_method_up_chain`, `ts_head_supertypes`), each walk at most `TS_BASE_WALK_DEPTH` classes up,
//! else among the method's declarations on same-named types (`ts_declared_method`), else
//! `resolve_method_on_pinned_type` (`match_ts_this_field_call`).

mod is_ts_class_member;
mod is_ts_token_char;
mod match_ts_this_field_call;
mod ts_base_walk_depth;
mod ts_call_ends_statement;
mod ts_class_lines;
mod ts_class_methods;
mod ts_declaration_head;
mod ts_declared_method;
mod ts_field_call;
mod ts_field_declaration;
mod ts_field_line;
mod ts_field_line_through_bases;
mod ts_field_memo;
mod ts_field_memo_clear;
mod ts_field_on_line;
mod ts_field_read;
mod ts_field_through_bases;
mod ts_head_supertypes;
mod ts_imported_node;
mod ts_injector;
mod ts_injects_instance;
mod ts_known_type_call;
mod ts_method_up_chain;
mod ts_named;
mod ts_named_class;
mod ts_named_type;
mod ts_own_method;
mod ts_returns_its_argument;
mod ts_this_field_parts;
mod ts_type_declared_in;
mod ts_wrapper_returns_argument;
pub(crate) use match_ts_this_field_call::match_ts_this_field_call;
pub(crate) use ts_field_memo::TsFieldMemo;
pub(crate) use ts_this_field_parts::ts_this_field_parts;
#[cfg(test)]
mod is_ts_class_member_tests;
#[cfg(test)]
mod is_ts_token_char_tests;
#[cfg(test)]
mod match_ts_this_field_call_tests;
#[cfg(test)]
mod ts_base_walk_tests;
#[cfg(test)]
mod ts_base_walk_import_tests;
#[cfg(test)]
mod ts_base_walk_depth_tests;
#[cfg(test)]
mod ts_call_ends_statement_tests;
#[cfg(test)]
mod ts_class_lines_tests;
#[cfg(test)]
mod ts_class_methods_tests;
#[cfg(test)]
mod ts_declaration_head_tests;
#[cfg(test)]
mod ts_declared_method_tests;
#[cfg(test)]
mod ts_field_call_tests;
#[cfg(test)]
mod ts_field_declaration_tests;
#[cfg(test)]
mod ts_field_line_through_bases_tests;
#[cfg(test)]
mod ts_field_memo_clear_tests;
#[cfg(test)]
mod ts_field_on_line_tests;
#[cfg(test)]
mod ts_field_through_bases_tests;
#[cfg(test)]
mod ts_head_supertypes_tests;
#[cfg(test)]
mod ts_imported_node_tests;
#[cfg(test)]
mod ts_injects_instance_tests;
#[cfg(test)]
mod ts_known_type_call_tests;
#[cfg(test)]
mod ts_method_up_chain_tests;
#[cfg(test)]
mod ts_named_class_tests;
#[cfg(test)]
mod ts_named_type_tests;
#[cfg(test)]
mod ts_own_method_tests;
#[cfg(test)]
mod ts_returns_its_argument_tests;
#[cfg(test)]
mod ts_this_field_parts_tests;
#[cfg(test)]
mod ts_type_declared_in_tests;
#[cfg(test)]
mod ts_wrapper_field_tests;
#[cfg(test)]
mod ts_wrapper_returns_argument_tests;
