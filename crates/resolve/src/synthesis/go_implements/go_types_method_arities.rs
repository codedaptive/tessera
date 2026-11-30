//! `GoTypes::method_arities`: the arities each method in a Go type's method set is declared with (fork 4fdda779,
//! callback-synthesizer.ts:1273-1309, `methodArities`).

use std::collections::HashSet;
use std::rc::Rc;

use super::go_signature_arity;
use super::go_types::{GoArities, GoTypes};

impl GoTypes<'_> {
    /// Over the type's `embed_closure`, each method's `params/results` arities (`go_signature_arity`), the
    /// standard-library table's for a method an outside embedding brings; `None` for a name one of whose own
    /// signatures does not read, which stays `None`. Memoized per type.
    pub(super) fn method_arities(&self, id: &str) -> Rc<GoArities> {
        if let Some(hit) = self.arities.borrow().get(id) {
            return Rc::clone(hit);
        }
        let mut arities = GoArities::new();
        for t in self.embed_closure(id) {
            for (name, signatures) in &self.own_methods(&t).signatures {
                let entry = arities.entry(name.clone()).or_insert_with(|| Some(HashSet::new()));
                let Some(known) = entry.as_mut() else {
                    continue;
                };
                match signatures.iter().map(|s| go_signature_arity(s.as_deref())).collect::<Option<Vec<_>>>() {
                    Some(read) => known.extend(read),
                    None => *entry = None,
                }
            }
            for methods in self.outside.get(&t).map_or(&[][..], |out| &out.stdlib) {
                for (name, arity) in methods {
                    if let Some(known) = arities.entry(name.clone()).or_insert_with(|| Some(HashSet::new())) {
                        known.insert(arity.clone());
                    }
                }
            }
        }
        let arities = Rc::new(arities);
        self.arities.borrow_mut().insert(id.to_string(), Rc::clone(&arities));
        arities
    }
}
