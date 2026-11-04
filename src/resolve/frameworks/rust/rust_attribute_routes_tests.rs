use super::rust_attribute_routes::rust_attribute_routes;
use crate::shared::Language;

#[test]
fn attribute_has_its_match_width_and_an_optional_next_function() {
    let text = "#[get(\"/x\")]\npub async fn show() {}\n#[post(\"/y\")]\nstruct X;";
    let found = rust_attribute_routes("api.rs", text, text);
    assert_eq!(found.nodes.len(), 2);
    assert_eq!(found.nodes[0].end_column, 12);
    assert_eq!(found.nodes[0].language, Language::Rust);
    assert_eq!(found.references.len(), 1);
    assert_eq!(found.references[0].reference_name, "show");
    assert_eq!((found.references[0].line, found.references[0].column), (1, 0));
}
