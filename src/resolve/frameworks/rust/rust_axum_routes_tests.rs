use super::rust_axum_routes::rust_axum_routes;

#[test]
fn only_top_level_handlers_are_routes_and_unbalanced_calls_are_ignored() {
    let text = ".route(\"/x\", get(|| async { cache.get(key) }).post(api::save))\n.route(\"/bad\", get(lost)";
    let found = rust_axum_routes("a.rs", text, text);
    assert_eq!(found.nodes.len(), 1);
    assert_eq!(found.nodes[0].name, "POST /x");
    assert_eq!(found.references[0].reference_name, "save");
    assert_eq!(found.references[0].column, u32::try_from(text.find("save").unwrap()).unwrap());
}
