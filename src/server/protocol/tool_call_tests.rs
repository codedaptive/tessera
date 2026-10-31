use super::ToolCall;
use crate::server::anchor::RepoAnchor;
use serde_json::{json, Map};

#[test]
fn carries_the_path_the_focus_the_arguments_and_the_anchor() {
    let mut args = Map::new();
    args.insert("query".into(), json!("x"));
    let call = ToolCall {
        project_path: "/r".into(),
        focus: vec!["a".into()],
        args: args.clone(),
        anchor: RepoAnchor {
            launch_dir: "/r".into(),
            root: "/r".into(),
            common_dir: None,
        },
    };
    let copy = call.clone();
    assert_eq!(copy, call);
    assert_eq!(copy.args, args);
}
