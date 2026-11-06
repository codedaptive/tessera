use super::cli_node;
use crate::shared::Node;
use serde_json::{json, Value};

fn node() -> Node {
    serde_json::from_value(json!({
        "id": "id-1", "kind": "function", "name": "util", "qualifiedName": "src/util.ts::util",
        "filePath": "src/util.ts", "language": "typescript", "startLine": 7, "endLine": 9,
        "startColumn": 0, "endColumn": 1, "signature": "(x: number)", "isExported": true, "updatedAt": 5,
    }))
    .unwrap()
}

#[test]
fn name_kind_path_and_start_line_in_the_forks_key_order() {
    let shape = Value::Object(cli_node(&node()));
    assert_eq!(
        serde_json::to_string(&shape).unwrap(),
        r#"{"name":"util","kind":"function","filePath":"src/util.ts","startLine":7}"#
    );
}
