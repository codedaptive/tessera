use super::impact_definition::impact_definition;

#[test]
fn is_the_forks_definition() {
    let definition = impact_definition();
    assert_eq!(definition["name"], "codegraph_impact");
    let properties = definition["inputSchema"]["properties"].as_object().unwrap();
    let names: Vec<&str> = properties.keys().map(String::as_str).collect();
    assert_eq!(names, ["symbol", "file", "depth", "projectPath"]);
    assert_eq!(properties["depth"]["default"], 2);
    assert_eq!(
        definition["inputSchema"]["required"],
        serde_json::json!(["symbol"])
    );
}
