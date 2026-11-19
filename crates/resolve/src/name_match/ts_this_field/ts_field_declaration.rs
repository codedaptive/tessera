//! `ts_field_declaration`: how a TS/JS class's own body declares a field.

use super::ts_call_ends_statement::ts_call_ends_statement;
use super::ts_class_lines::ts_class_lines;
use super::ts_field_line::TsFieldLine;
use super::ts_field_on_line::ts_field_on_line;
use super::ts_wrapper_returns_argument::ts_wrapper_returns_argument;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Node;
use std::collections::HashSet;

/// The declaration `on_line`, read on line `row` of `cls`'s `lines`, gives (fork `tsFieldRead`, `name-matcher.ts:
/// 30371-30383`, without its element type): a declaration with no wrapper and no injector as it is. A wrapper's or an
/// injector's call gives one only when it ends its statement (`ts_call_ends_statement`) and a wrapper only when it
/// returns its argument (`ts_wrapper_returns_argument`); None otherwise.
fn field_read(
    on_line: TsFieldLine,
    cls: &Node,
    lines: &[String],
    row: usize,
    (r, ctx, imports): (&UnresolvedRef, &dyn ResolutionContext, &JsImportResolver),
    reading: &mut HashSet<(String, String)>,
) -> Option<TsFieldLine> {
    if on_line.via.is_none() && !on_line.injector {
        return Some(on_line);
    }
    if !ts_call_ends_statement(lines, row, on_line.open) {
        return None;
    }
    match &on_line.via {
        Some(via) if !ts_wrapper_returns_argument(cls, via, r, ctx, imports, reading) => None,
        _ => Some(on_line),
    }
}

/// How `cls`'s body declares `field`: the first of its lines that holds the field (`ts_field_on_line`) and gives a
/// declaration (`field_read`) decides, a line that gives none read past (fork `tsFieldDeclaration`,
/// `name-matcher.ts:30312-30343`, the whole-token branch). A typed field, a `typeof` value type or a `new`
/// initializer gives its type, a constructor's `this.child = new Service()` included; a wrapper or an injector gives
/// the type it is passed, its `injector` set when an injector hands it back (the fork asks `tsInjectsInstance`
/// :30396-30410, not ported, whether one does). None when no line gives one, so the walk up the bases goes on only
/// then. `reading` holds the pairs of class id and field being read (fork :30325-30326): a wrapper's holder field can
/// lead back to one, which then gives none. The fork's memo per context is not ported.
pub(super) fn ts_field_declaration(
    cls: &Node,
    field: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    imports: &JsImportResolver,
    reading: &mut HashSet<(String, String)>,
) -> Option<TsFieldLine> {
    let key = (cls.id.clone(), field.to_owned());
    if !reading.insert(key.clone()) {
        return None;
    }
    let lines = ts_class_lines(cls, ctx);
    let found = lines.iter().enumerate().filter(|(_, line)| line.contains(field)).find_map(|(row, line)| {
        field_read(ts_field_on_line(line, field)?, cls, &lines, row, (r, ctx, imports), reading)
    });
    reading.remove(&key);
    found
}
