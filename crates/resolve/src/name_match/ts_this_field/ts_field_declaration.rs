//! `ts_field_declaration`: how a TS/JS class's own body declares a field.

use super::ts_call_ends_statement::ts_call_ends_statement;
use super::ts_class_lines::ts_class_lines;
use super::ts_field_line::TsFieldLine;
use super::ts_field_on_line::ts_field_on_line;
use super::ts_injects_instance::ts_injects_instance;
use super::ts_wrapper_returns_argument::ts_wrapper_returns_argument;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Node;
use std::collections::HashSet;

/// The declaration `on_line`, read on line `row` of `cls`'s `lines`, gives (fork `tsFieldRead`, `name-matcher.ts:
/// 30371-30383`, without its element type): a declaration with no wrapper and no injector as it is. A wrapper's or an
/// injector's call gives one only when it ends its statement (`ts_call_ends_statement`), a wrapper only when it
/// returns its argument (`ts_wrapper_returns_argument`), and an injector, bare or inside the wrapper, only when it
/// hands back an instance (`ts_injects_instance`); None otherwise.
fn field_read(
    on_line: TsFieldLine,
    cls: &Node,
    lines: &[String],
    row: usize,
    (r, ctx, imports): (&UnresolvedRef, &dyn ResolutionContext, &JsImportResolver),
    reading: &mut HashSet<(String, String)>,
) -> Option<TsFieldLine> {
    if on_line.via.is_none() && on_line.injector.is_none() {
        return Some(on_line);
    }
    let vouched = ts_call_ends_statement(lines, row, on_line.open)
        && on_line.via.as_ref().is_none_or(|via| ts_wrapper_returns_argument(cls, via, r, ctx, imports, reading))
        && on_line.injector.is_none_or(|injector| ts_injects_instance(cls, injector, ctx));
    vouched.then_some(on_line)
}

/// How `cls`'s body declares `field`: the first of its lines that holds the field (`ts_field_on_line`) and gives a
/// declaration (`field_read`) decides, a line that gives none read past (fork `tsFieldDeclaration`,
/// `name-matcher.ts:30312-30343`, the whole-token branch). A typed field, a `typeof` value type or a `new`
/// initializer gives its type, a constructor's `this.child = new Service()` included; a vouched wrapper gives the
/// type it is passed, a vouched injector the type it is given (its type argument when written). None when no line
/// gives one, so the walk up the bases goes on only then. `reading` holds the pairs of class id and field being
/// read (fork :30325-30326): a wrapper's holder field can lead back to one, which then gives none. The fork's memo
/// per context is not ported.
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
