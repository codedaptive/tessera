//! `GoTypes::wanted_arities`: the arities an implementer may declare an interface's methods with (fork 4fdda779,
//! callback-synthesizer.ts:1310-1332, `wantedArities`).

use std::collections::HashSet;

use super::go_grpc_server_arity;
use super::go_types::{GoArities, GoTypes};

impl GoTypes<'_> {
    /// The interface's own `method_arities`, each method its declarations in the interface's `embed_closure` name
    /// also taking the arity a gRPC server implements it with (`go_grpc_server_arity`), so the structs serving a
    /// client interface's service stay linked. When one of those signatures is no gRPC client's, the interface's own
    /// arities alone. A method only a standard-library embedding asks for keeps the table's arity.
    pub(super) fn wanted_arities(&self, iface_id: &str) -> GoArities {
        let own = self.method_arities(iface_id);
        let mut wanted = GoArities::new();
        for t in self.embed_closure(iface_id) {
            for (name, signatures) in &self.own_methods(&t).signatures {
                let arities = wanted
                    .entry(name.clone())
                    .or_insert_with(|| Some(own.get(name).cloned().flatten().unwrap_or_default()))
                    .get_or_insert_with(HashSet::new);
                for signature in signatures {
                    let Some(served) = go_grpc_server_arity(signature.as_deref()) else {
                        return GoArities::clone(&own);
                    };
                    arities.insert(served);
                }
            }
        }
        for (name, arities) in own.iter() {
            wanted.entry(name.clone()).or_insert_with(|| arities.clone());
        }
        wanted
    }
}
