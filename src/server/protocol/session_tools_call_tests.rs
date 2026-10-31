use super::fake_tool::{echo, FailingTool};
use super::{Session, ToolRegistry};
use crate::server::anchor::{resolve_repo_anchor, MISSING_PROJECT_PATH_TEXT};
use crate::server::test_repo::{add_worktree, init_repo, TempDir};
use serde_json::{json, Value};
use std::path::PathBuf;

struct Fixture {
    tmp: TempDir,
    repo: PathBuf,
    session: Session,
}

fn fixture(tag: &str, focus: &[&str]) -> Fixture {
    let tmp = TempDir::new(tag);
    let repo = init_repo(&tmp.join("repo"));
    let mut registry = ToolRegistry::new();
    registry.register(echo("codegraph_explore"));
    registry.register(Box::new(FailingTool));
    let focus: Vec<String> = focus.iter().map(|s| s.to_string()).collect();
    let session = Session::new(Some(resolve_repo_anchor(&repo)), &focus, registry);
    Fixture { tmp, repo, session }
}

fn call(session: &Session, params: Value) -> Value {
    let line =
        json!({"jsonrpc": "2.0", "id": 5, "method": "tools/call", "params": params}).to_string();
    serde_json::from_str(&session.handle_line(&line).unwrap()).unwrap()
}

fn text_of(reply: &Value) -> String {
    assert_eq!(reply["result"]["isError"], Value::Null, "{reply}");
    reply["result"]["content"][0]["text"]
        .as_str()
        .expect("text")
        .to_string()
}

#[test]
fn a_missing_or_blank_tool_name_is_invalid_params() {
    let f = fixture("call-noname", &[]);
    for params in [
        json!({}),
        json!({"name": "  "}),
        json!({"name": 3}),
        json!("x"),
        Value::Null,
    ] {
        let reply = call(&f.session, params.clone());
        assert_eq!(
            reply["error"],
            json!({"code": -32602, "message": "Missing tool name"}),
            "{params}"
        );
    }
}

#[test]
fn an_unknown_tool_is_invalid_params_naming_it() {
    let f = fixture("call-unknown", &[]);
    let reply = call(
        &f.session,
        json!({"name": "codegraph_nope", "arguments": {"projectPath": f.repo}}),
    );
    assert_eq!(
        reply["error"],
        json!({"code": -32602, "message": "Unknown tool: codegraph_nope"})
    );
}

#[test]
fn a_call_without_project_path_gets_exactly_the_missing_argument_text() {
    let f = fixture("call-missing", &[]);
    for params in [
        json!({"name": "codegraph_explore", "arguments": {"query": "x"}}),
        json!({"name": "codegraph_explore"}),
    ] {
        assert_eq!(
            text_of(&call(&f.session, params)),
            MISSING_PROJECT_PATH_TEXT
        );
    }
}

#[test]
fn a_call_inside_the_anchor_reaches_the_tool_with_the_resolved_path_and_the_focus() {
    let f = fixture("call-inside", &["src/", "lib", "src"]);
    let wt = f.tmp.join("wt");
    add_worktree(&f.repo, &wt);
    let args = json!({"query": "x", "projectPath": "src", "__cgSessionFocus": ["evil"], "__cgSessionTools": ["all"]});
    let echoed: Value = serde_json::from_str(&text_of(&call(
        &f.session,
        json!({"name": "codegraph_explore", "arguments": args}),
    )))
    .unwrap();
    let resolved = f.repo.join("src").to_str().unwrap().to_string();
    assert_eq!(echoed["projectPath"], json!(resolved));
    assert_eq!(echoed["focus"], json!(["src", "lib"]));
    assert_eq!(
        echoed["args"],
        json!({"query": "x", "projectPath": resolved})
    );
    assert_eq!(echoed["anchorRoot"], json!(f.repo.to_str().unwrap()));
    let in_wt: Value = serde_json::from_str(&text_of(&call(
        &f.session,
        json!({"name": "codegraph_explore", "arguments": {"projectPath": wt}}),
    )))
    .unwrap();
    assert_eq!(in_wt["projectPath"], json!(wt.to_str().unwrap()));
}

#[test]
fn a_call_outside_the_anchor_gets_guidance_and_the_tool_is_not_called() {
    let f = fixture("call-outside", &[]);
    let other = init_repo(&f.tmp.join("other"));
    let text = text_of(&call(
        &f.session,
        json!({"name": "codegraph_fail", "arguments": {"projectPath": other}}),
    ));
    assert!(
        text.starts_with(
            "This codegraph session answers only for the repository it was launched in"
        ),
        "{text}"
    );
    assert!(text.contains(f.repo.to_str().unwrap()), "{text}");
}

#[test]
fn a_tool_fault_is_an_internal_error() {
    let f = fixture("call-fault", &[]);
    let reply = call(
        &f.session,
        json!({"name": "codegraph_fail", "arguments": {"projectPath": f.repo}}),
    );
    assert_eq!(
        reply["error"],
        json!({"code": -32603, "message": "Internal error: boom"})
    );
}

#[test]
fn a_session_with_no_anchor_answers_the_restart_guidance() {
    let mut registry = ToolRegistry::new();
    registry.register(echo("codegraph_explore"));
    let session = Session::new(None, &[], registry);
    let text = text_of(&call(
        &session,
        json!({"name": "codegraph_explore", "arguments": {"projectPath": "/x"}}),
    ));
    assert!(text.contains("did not report the directory"), "{text}");
}
