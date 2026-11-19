use super::extract_vue_routes::extract_vue_routes;

// Fork vue-router.ts:424-426.
#[test]
fn zut_a_file_without_routes_extracts_nothing() {
    let result = extract_vue_routes("src/app.ts", "const value = 1");
    assert!(result.nodes.is_empty());
    assert!(result.references.is_empty());
}

// Extracting a node reads the clock for updated_at.
#[cfg(test)]
mod integration {
    use super::extract_vue_routes;
    use ::shared::{EdgeKind, Language, NodeKind, ReferenceKind};

    // Fork vue-router.ts:424-479.
    #[test]
    fn zit_extracts_a_route_and_its_lazy_component_reference() {
        let result = extract_vue_routes("src/router.ts", "const routes = [{ path: '/login', component: () => import('@/views/Login.vue') }]");
        assert_eq!(result.nodes.len(), 1);
        assert_eq!(result.nodes[0].id, "route:src/router.ts:1:/login:vue");
        assert_eq!(result.nodes[0].kind, NodeKind::Route);
        assert_eq!(result.nodes[0].language, Language::Typescript);
        assert_eq!(result.references.len(), 1);
        assert_eq!(result.references[0].reference_name, "import:@/views/Login.vue#Login");
        assert_eq!(result.references[0].reference_kind, ReferenceKind::Edge(EdgeKind::Calls));
        assert_eq!(result.references[0].candidates, Some(vec!["Login".into()]));
    }

    // Fork vue-router.ts:216-217: the same-line, same-path id limit is kept by ruling.
    #[test]
    fn zit_different_names_on_same_line_and_path_share_an_id() {
        let result = extract_vue_routes("src/router.ts", "const routes = [{ name: 'one', path: '/same', component: One }, { name: 'two', path: '/same', component: Two }]");
        assert_eq!(result.nodes.len(), 2);
        assert_eq!(result.nodes[0].id, "route:src/router.ts:1:/same:vue");
        assert_eq!(result.nodes[1].id, "route:src/router.ts:1:/same:vue");
        assert_eq!(result.references.len(), 2);
        assert_eq!(result.references[0].from_node_id, "route:src/router.ts:1:/same:vue");
        assert_eq!(result.references[1].from_node_id, "route:src/router.ts:1:/same:vue");
    }
}
