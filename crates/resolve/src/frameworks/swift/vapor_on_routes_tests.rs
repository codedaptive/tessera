use super::vapor_on_routes::vapor_on_routes;

#[test]
fn on_routes_use_the_written_method_and_only_unlabeled_path_strings() {
    let source = "routes.on(.POST, \"import\", body: .collect(maxSize: \"1mb\"), use: importTodos)";
    let found = vapor_on_routes(
        "routes.swift",
        source,
        source,
        &Default::default(),
        &Default::default(),
    );
    assert_eq!(found.nodes.len(), 1);
    assert_eq!(found.nodes[0].name, "POST /import");
    assert_eq!(found.references[0].reference_name, "@importTodos");
}
