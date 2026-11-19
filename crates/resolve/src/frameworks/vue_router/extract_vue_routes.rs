//! `extract_vue_routes`: a routes file's route nodes and their component references (fork
//! frameworks/vue-router.ts:351-354,424-479).

use super::{
    parse_vue_routes::parse_vue_routes, vue_file_language::vue_file_language, vue_route_entry::VueRouteEntry,
    vue_route_id::vue_route_id,
};
use crate::frameworks::FrameworkExtractionResult;
use ::resolve_base::types::UnresolvedRef;
use ::shared::{EdgeKind, Language, Node, NodeKind, ReferenceKind};

/// One `route` node per route `parse_vue_routes` reads, named by its path at its `path` field's line. A route
/// naming a component gets a `calls` reference to it (`Home`, or `import:<spec>#<Tail>` for a lazy import) with the
/// component as its candidate: a `calls` candidate is not narrowed to the router file's language, so a `.vue`
/// component survives it (:447-452). Each layout around the route gets a `references` reference `layout:<…>`.
pub(super) fn extract_vue_routes(file_path: &str, content: &str) -> FrameworkExtractionResult {
    let language = vue_file_language(file_path);
    let mut result = FrameworkExtractionResult::default();
    for entry in parse_vue_routes(content, file_path) {
        let node = route_node(file_path, &entry, language);
        let reference = |name: String, kind: EdgeKind, candidates: Option<Vec<String>>| UnresolvedRef {
            from_node_id: node.id.clone(),
            reference_name: name,
            reference_kind: ReferenceKind::Edge(kind),
            line: entry.line,
            column: 0,
            file_path: file_path.to_string(),
            language,
            candidates,
            row_id: None,
            name_tail: None,
        };
        if let Some(component) = &entry.component {
            let name = component_ref_name(component, entry.spec.as_deref());
            result.references.push(reference(name, EdgeKind::Calls, Some(vec![component.clone()])));
        }
        for layout in &entry.layouts {
            let name = format!("layout:{}", component_ref_name(&layout.component, layout.spec.as_deref()));
            result.references.push(reference(name, EdgeKind::References, None));
        }
        result.nodes.push(node);
    }
    result
}

/// :351-354: the bare name for an identifier, `import:<spec>#<component>` for a lazy import.
fn component_ref_name(component: &str, spec: Option<&str>) -> String {
    spec.map_or_else(|| component.to_string(), |spec| format!("import:{spec}#{component}"))
}

/// :432-444: the route at its line, columns 0/0.
fn route_node(file_path: &str, entry: &VueRouteEntry, language: Language) -> Node {
    Node {
        id: vue_route_id(file_path, entry.line, &entry.path),
        kind: NodeKind::Route,
        name: entry.path.clone(),
        qualified_name: format!("{file_path}::route:{}", entry.path),
        file_path: file_path.to_string(),
        language,
        start_line: entry.line,
        end_line: entry.line,
        start_column: 0,
        end_column: 0,
        docstring: None,
        signature: None,
        visibility: None,
        is_exported: None,
        is_async: None,
        is_static: None,
        is_abstract: None,
        decorators: None,
        type_parameters: None,
        return_type: None,
        updated_at: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .ok()
            .and_then(|elapsed| i64::try_from(elapsed.as_millis()).ok())
            .unwrap_or_default(),
    }
}
