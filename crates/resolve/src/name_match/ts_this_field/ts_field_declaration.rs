//! `ts_field_declaration`: the type a TS/JS class's own body declares a field with.

use super::ts_class_lines::ts_class_lines;
use super::ts_field_on_line::ts_field_on_line;
use super::ts_field_read::TsFieldRead;
use ::resolve_base::context::ResolutionContext;
use ::shared::Node;

/// The type `cls`'s body gives `field`: the first of its lines that holds the field and declares it decides (fork
/// `tsFieldDeclaration`, `name-matcher.ts:30312-30357`, the whole-token branch, every line containing the field
/// read with `tsFieldOnLine`). A typed field or a `new` initializer gives its type, a constructor's
/// `this.child = new Service()` included. A declaration this port does not read (`TsFieldRead::Unhandled`) ends the
/// search with None: the fork either reads a type there that the port cannot (a `typeof` value, a wrapper or an
/// injector the fork vouches for, `tsFieldRead` :30371-30383) or reads on past a wrapper it cannot vouch for, and
/// stopping never invents an edge. None when no line declares the field.
pub(crate) fn ts_field_declaration(cls: &Node, field: &str, ctx: &dyn ResolutionContext) -> Option<String> {
    let read = ts_class_lines(cls, ctx)
        .iter()
        .filter(|line| line.contains(field))
        .find_map(|line| ts_field_on_line(line, field))?;
    match read {
        TsFieldRead::Type(type_name) => Some(type_name),
        TsFieldRead::Unhandled => None,
    }
}
