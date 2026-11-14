//! `Loaded`: a value a lazy loader hands over, as far as its source says (4fdda779 frameworks/react.ts:1517-1531).

use std::collections::HashMap;

/// The module an `import('./x')` loads, one export of it, a name of the declaring file, an object literal (read in
/// the scope it is written in), or the array a `Promise.all([…])` resolves to.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Loaded {
    Module { spec: String },
    Export { spec: String, name: String },
    Name { name: String },
    Object { text: String, scope: ScopeId },
    Array { items: Vec<Option<Loaded>> },
}

/// Which scope in a `Scopes` arena.
pub(super) type ScopeId = usize;

/// The scopes one evaluation makes, each the names a loader binds to what they hold (`None` for a value it does not
/// read). The fork's object values hold their scope by reference, so a binding made after an object literal is read
/// is still seen through it; an arena keeps that without reference cycles.
#[derive(Default)]
pub(super) struct Scopes(pub(super) Vec<HashMap<String, Option<Loaded>>>);

impl Scopes {
    /// A new scope holding what `from` holds, or nothing.
    pub(super) fn open(&mut self, from: Option<ScopeId>) -> ScopeId {
        let names = from.map(|id| self.0[id].clone()).unwrap_or_default();
        self.0.push(names);
        self.0.len() - 1
    }

    pub(super) fn bind(&mut self, scope: ScopeId, name: &str, value: Option<Loaded>) {
        self.0[scope].insert(name.to_string(), value);
    }

    /// What a name holds in a loader: what it binds there, or else a name of the declaring file
    /// (frameworks/react.ts:1876-1879, `nameValue`).
    pub(super) fn name_value(&self, name: &str, scope: ScopeId) -> Option<Loaded> {
        match self.0[scope].get(name) {
            Some(bound) => bound.clone(),
            None => Some(Loaded::Name {
                name: name.to_string(),
            }),
        }
    }
}
