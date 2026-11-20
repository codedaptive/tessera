//! The dotted module a Python import mapping names.

use crate::types::ImportMapping;

/// The dotted module the Python import mapping `m` names: a namespace import (`import a.b [as m]`) its source; a
/// from-import the source joined with the exported name, with no `.` between when the source is only dots
/// (`from . import mod` is `.mod`, `from .. import mod` is `..mod`) and with one otherwise (`from .pkg import mod` is
/// `.pkg.mod`, `from pkg import mod as m` is `pkg.mod`). An exported name `*` stands for the local name (fork
/// import-resolver.ts:3741); the Python extractor gives a from-import no `*` mapping (`from pkg import *` binds
/// nothing), so only that site spells it out.
///
/// The fork writes the dots rule two ways: `source.endsWith('.')` (import-resolver.ts:3742-3746, index.ts:3709-3713)
/// and `/^\.+$/.test(source)` (name-matcher.ts:1225-1226). They agree on every source Python accepts: a from-import's
/// source ends in `.` only when it is all dots (`from pkg. import x` is a syntax error), so one rule serves all three.
pub fn python_import_module_path(m: &ImportMapping) -> String {
    if m.is_namespace {
        return m.source.clone();
    }
    let name = if m.exported_name == "*" { &m.local_name } else { &m.exported_name };
    if !m.source.is_empty() && m.source.chars().all(|c| c == '.') {
        format!("{}{name}", m.source)
    } else {
        format!("{}.{name}", m.source)
    }
}
