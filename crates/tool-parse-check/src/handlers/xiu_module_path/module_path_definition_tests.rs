use super::module_path_definition;
use serde_json::json;

#[test]
fn zut_module_path_definition() {
    let definition = module_path_definition();
    let rows = [
        ("/name", json!("codegraph_module_path")),
        ("/inputSchema/required", json!(["file", "language"])),
        ("/inputSchema/properties/file/type", json!("string")),
        ("/inputSchema/properties/language/type", json!("string")),
        ("/inputSchema/properties/projectPath/type", json!("string")),
        ("/annotations/readOnlyHint", json!(true)),
    ];
    for (pointer, expected) in rows {
        assert_eq!(definition.pointer(pointer), Some(&expected), "{pointer}");
    }
}
