//! Interface dispatch edges (4fdda779, callback-synthesizer.ts:1740-1888).

use std::collections::HashSet;

use super::interface_base_methods::interface_base_methods;
use super::interface_method_edges::interface_method_edges;
use crate::resolve::context::ResolutionContext;
use crate::resolve::synthesis::SynthesisGraph;
use crate::shared::{Edge, EdgeKind, Language, NodeKind};

/// Bridge base declarations to their concrete overrides (4fdda779:1805-1881).
pub fn interface_override_edges(
    graph: &dyn SynthesisGraph,
    ctx: &dyn ResolutionContext,
) -> Vec<Edge> {
    let mut methods_of = interface_base_methods(graph);
    let mut seen = HashSet::new();
    let mut edges = Vec::new();
    // Go's type_alias walk, embedding rules and promotions are owed to resolve-go
    // (4fdda779:1792-1809,1819-1833,1844,1883-1918); only nominal pairing runs here.
    for kind in [NodeKind::Class, NodeKind::Struct, NodeKind::Union] {
        for concrete in graph.nodes_of_kind(kind) {
            let sups = graph.edges_out(&concrete.id, &[EdgeKind::Implements, EdgeKind::Extends]);
            if sups.is_empty() {
                continue;
            }
            let impl_methods: Vec<_> = methods_of(&concrete)
                .into_iter()
                .filter(|method| iface_language(method.language))
                .collect();
            if impl_methods.is_empty() {
                continue;
            }
            for sup in sups {
                let Some(base) = graph.node_by_id(&sup.target) else {
                    continue;
                };
                if base.id == concrete.id || !iface_language(base.language) {
                    continue;
                }
                edges.extend(interface_method_edges(
                    &methods_of(&base),
                    &impl_methods,
                    ctx,
                    &mut seen,
                ));
            }
        }
    }
    edges
}

fn iface_language(language: Language) -> bool {
    // Explicit nominal-subtyping languages (4fdda779, callback-synthesizer.ts:859-862).
    matches!(
        language,
        Language::Java
            | Language::Kotlin
            | Language::Csharp
            | Language::Typescript
            | Language::Tsx
            | Language::Javascript
            | Language::Jsx
            | Language::Swift
            | Language::Scala
            | Language::Go
            | Language::Rust
            | Language::Arkts
    )
}
