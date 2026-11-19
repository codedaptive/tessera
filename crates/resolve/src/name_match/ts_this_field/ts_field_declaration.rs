//! `ts_field_declaration`: how a TS/JS class's own body declares a field.

use super::ts_class_lines::ts_class_lines;
use super::ts_field_on_line::ts_field_on_line;
use super::ts_field_read::TsFieldRead;
use ::resolve_base::context::ResolutionContext;
use ::shared::Node;

/// How `cls`'s body declares `field`: the first of its lines that holds the field and declares it decides (fork
/// `tsFieldDeclaration`, `name-matcher.ts:30312-30343`, the whole-token branch, every line containing the field
/// read with `tsFieldOnLine`). A typed field or a `new` initializer gives its type, a constructor's
/// `this.child = new Service()` included. A declaration this port does not read is `TsFieldRead::Unhandled`, and
/// later lines are not read past it: the fork either reads a type there that the port cannot (a `typeof` value, a
/// wrapper or an injector the fork vouches for, `tsFieldRead` :30371-30383) or reads on past a wrapper it cannot vouch
/// for. None when no line declares the field, so the walk up the bases goes on only then.
pub(crate) fn ts_field_declaration(cls: &Node, field: &str, ctx: &dyn ResolutionContext) -> Option<TsFieldRead> {
    ts_class_lines(cls, ctx)
        .iter()
        .filter(|line| line.contains(field))
        .find_map(|line| ts_field_on_line(line, field))
}
