use super::ToolCall;
use crate::server::anchor::RepoAnchor;
use crate::server::projects::{open_fake_project, OpenProjects};
use serde_json::{json, Map};
use std::sync::Arc;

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
        projects: Arc::new(OpenProjects::new(open_fake_project(), None)),
    };
    let copy = call.clone();
    assert_eq!(copy.project_path, call.project_path);
    assert_eq!(copy.focus, call.focus);
    assert_eq!(copy.anchor, call.anchor);
    assert_eq!(copy.args, args);
    assert!(Arc::ptr_eq(&copy.projects, &call.projects));
}
