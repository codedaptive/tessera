use super::extract_rust::extract_rust;

#[test]
fn extension_guard_comments_and_pass_order() {
    let text = "// #[get(\"/comment\")]\n.route(\"/axum\", get(list));\n#[post(\"/attribute\")]\nfn create() {}\nweb::resource(\"/actix\").to(show)";
    assert!(extract_rust("a.txt", text).nodes.is_empty());
    let found = extract_rust("a.rs", text);
    assert_eq!(found.nodes.iter().map(|n| n.name.as_str()).collect::<Vec<_>>(), ["POST /attribute", "GET /axum", "ANY /actix"]);
    assert_eq!(found.references.iter().map(|r| r.reference_name.as_str()).collect::<Vec<_>>(), ["create", "list", "show"]);
}
