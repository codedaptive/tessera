//! Same-name override pairing and emission (4fdda779, callback-synthesizer.ts:1834-1881).

use std::collections::{HashMap, HashSet};

use crate::resolve::context::ResolutionContext;
use crate::resolve::synthesis::MAX_CALLBACKS_PER_CHANNEL;
use crate::shared::{Edge, EdgeKind, Language, Node, Provenance};

pub(super) fn interface_method_edges(
    base_methods: &[Node],
    impl_methods: &[Node],
    ctx: &dyn ResolutionContext,
    seen: &mut HashSet<String>,
) -> Vec<Edge> {
    let impls_by_name = group_methods(impl_methods);
    let bases_by_name = group_methods(base_methods);
    let mut edges = Vec::new();
    for base in base_methods {
        if edges.len() >= MAX_CALLBACKS_PER_CHANNEL {
            break;
        }
        let Some(impls) = impls_by_name.get(base.name.as_str()) else {
            continue;
        };
        let candidates = if impls.len() > 1 || bases_by_name[base.name.as_str()].len() > 1 {
            overrides_of(base, impls, ctx)
        } else {
            impls.clone()
        };
        for method in candidates {
            if edges.len() >= MAX_CALLBACKS_PER_CHANNEL {
                break;
            }
            if unrelated(base, method) || !seen.insert(format!("{}>{}", base.id, method.id)) {
                continue;
            }
            edges.push(Edge {
                source: base.id.clone(),
                target: method.id.clone(),
                kind: EdgeKind::Calls,
                line: Some(base.start_line),
                column: None,
                provenance: Some(Provenance::Heuristic),
                metadata: Some(serde_json::Map::from_iter([
                    ("synthesizedBy".into(), "interface-impl".into()),
                    ("via".into(), method.name.clone().into()),
                    (
                        "registeredAt".into(),
                        format!("{}:{}", method.file_path, method.start_line).into(),
                    ),
                ])),
            });
        }
    }
    edges
}

fn group_methods(methods: &[Node]) -> HashMap<&str, Vec<&Node>> {
    let mut by_name = HashMap::<&str, Vec<&Node>>::new();
    for method in methods {
        by_name.entry(&method.name).or_default().push(method);
    }
    by_name
}

fn overrides_of<'a>(
    _base: &Node,
    methods: &[&'a Node],
    _ctx: &dyn ResolutionContext,
) -> Vec<&'a Node> {
    // Pass-through (4fdda779, override-parameters.ts:79-81); the java/kotlin/csharp/scala
    // parameter branch is owed to resolve-jvm. Swift and Rust retain every overload.
    methods.to_vec()
}

fn unrelated(base: &Node, method: &Node) -> bool {
    // JS/TS statics override statics only (4fdda779, callback-synthesizer.ts:1864-1868).
    base.id == method.id
        || (matches!(
            method.language,
            Language::Typescript | Language::Tsx | Language::Javascript | Language::Jsx
        ) && (base.is_static == Some(true)) != (method.is_static == Some(true)))
}
