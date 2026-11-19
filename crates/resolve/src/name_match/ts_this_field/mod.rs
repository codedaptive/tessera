//! TypeScript and JavaScript calls on a field of the caller's own class, `this.<field>.<method>()` (fork
//! `name-matcher.ts:24961-24974`, `matchTsThisFieldCall` :30821-30881): the reference's name split into field and
//! method (`ts_this_field_parts`), the field's type read off the class body (`ts_class_lines`, `ts_field_on_line`,
//! `ts_field_declaration`) or a base's up the classes it extends (`ts_field_through_bases`, `ts_named_class`), and the
//! method looked up on that type or up its supertypes (`ts_own_method`, `ts_method_up_chain`, `ts_head_supertypes`,
//! `ts_named_type`), both walks at most `TS_BASE_WALK_DEPTH` classes up (`match_ts_this_field_call`).

mod is_ts_class_member;
mod match_ts_this_field_call;
mod ts_base_walk_depth;
mod ts_class_lines;
mod ts_field_declaration;
mod ts_field_on_line;
mod ts_field_read;
mod ts_field_through_bases;
mod ts_head_supertypes;
mod ts_imported_node;
mod ts_method_up_chain;
mod ts_named_class;
mod ts_named_type;
mod ts_own_method;
mod ts_this_field_parts;
pub(crate) use match_ts_this_field_call::match_ts_this_field_call;
pub(crate) use ts_this_field_parts::ts_this_field_parts;
#[cfg(test)]
mod is_ts_class_member_tests;
#[cfg(test)]
mod match_ts_this_field_call_tests;
#[cfg(test)]
mod ts_base_walk_tests;
#[cfg(test)]
mod ts_base_walk_import_tests;
#[cfg(test)]
mod ts_base_walk_depth_tests;
#[cfg(test)]
mod ts_class_lines_tests;
#[cfg(test)]
mod ts_field_declaration_tests;
#[cfg(test)]
mod ts_field_on_line_tests;
#[cfg(test)]
mod ts_field_through_bases_tests;
#[cfg(test)]
mod ts_head_supertypes_tests;
#[cfg(test)]
mod ts_imported_node_tests;
#[cfg(test)]
mod ts_method_up_chain_tests;
#[cfg(test)]
mod ts_named_class_tests;
#[cfg(test)]
mod ts_named_type_tests;
#[cfg(test)]
mod ts_own_method_tests;
#[cfg(test)]
mod ts_this_field_parts_tests;
