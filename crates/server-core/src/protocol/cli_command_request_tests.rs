use super::CliCommandRequest;
use serde_json::json;
use std::collections::BTreeMap;
use std::path::PathBuf;

#[test]
fn zut_cli_command_request_wire_shape() {
    let full = json!({"command": "callers", "args": ["main", "--json"], "launchDir": "/l", "start": "/l/s",
                      "startIsRoot": true, "glyphs": {"unicode": true}, "env": {"NO_COLOR": "1"}, "stdin": "x"});
    let request = CliCommandRequest {
        command: "callers".into(),
        args: vec!["main".into(), "--json".into()],
        launch_dir: PathBuf::from("/l"),
        start: PathBuf::from("/l/s"),
        start_is_root: true,
        glyphs: json!({"unicode": true}),
        env: BTreeMap::from([("NO_COLOR".to_string(), "1".to_string())]),
        stdin: Some("x".into()),
    };
    assert_eq!(serde_json::to_value(&request).unwrap(), full);
    assert_eq!(serde_json::from_value::<CliCommandRequest>(full).unwrap(), request);

    let bare = json!({"command": "files", "args": [], "launchDir": "/l", "start": "/l"});
    let defaulted = serde_json::from_value::<CliCommandRequest>(bare).unwrap();
    assert_eq!(
        (defaulted.start_is_root, defaulted.glyphs, defaulted.env.len(), defaulted.stdin),
        (false, json!(null), 0, None)
    );
    assert!(serde_json::from_value::<CliCommandRequest>(json!({"command": "files"})).is_err());
}
