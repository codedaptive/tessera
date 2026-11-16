//! TypeScript and JavaScript calls on a field of the caller's own class, `this.<field>.<method>()` (fork
//! `name-matcher.ts:24961-24974`, `matchTsThisFieldCall` :30821-30881): the reference's name split into field and
//! method (`ts_this_field_parts`), the field's type read off the class body (`ts_class_lines`, `ts_field_on_line`,
//! `ts_field_declaration`) and the method looked up on that type (`ts_own_method`, `match_ts_this_field_call`).

mod match_ts_this_field_call;
mod ts_class_lines;
mod ts_field_declaration;
mod ts_field_on_line;
mod ts_field_read;
mod ts_own_method;
mod ts_this_field_parts;
pub(crate) use match_ts_this_field_call::match_ts_this_field_call;
pub(crate) use ts_this_field_parts::ts_this_field_parts;
#[cfg(test)]
mod match_ts_this_field_call_tests;
#[cfg(test)]
mod ts_class_lines_tests;
#[cfg(test)]
mod ts_field_declaration_tests;
#[cfg(test)]
mod ts_field_on_line_tests;
#[cfg(test)]
mod ts_own_method_tests;
#[cfg(test)]
mod ts_this_field_parts_tests;
