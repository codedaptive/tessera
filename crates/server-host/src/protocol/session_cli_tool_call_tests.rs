use super::session_builder_support_tests::marker;
use super::Session;
use crate::engine::Engine;
use ::server_core::projects::{open_fake_project, OpenProjects};
use ::server_core::protocol::{CliIndexGate, SessionCall, Tool, ToolCall, ToolRegistry, ToolResult};
use ::shared::test_repo::TempDir;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

/// Answers with the anchor root and the CLI index root its call carries, and counts its calls.
struct RootProbe {
    calls: Arc<AtomicUsize>,
}

impl Tool for RootProbe {
    fn name(&self) -> &str {
        "codegraph_explore"
    }

    fn definition(&self) -> Value {
        json!({"name": self.name(), "inputSchema": {"type": "object"}})
    }

    fn call(&self, _: &ToolCall) -> Result<ToolResult, String> {
        Err("the session context was not dispatched".into())
    }

    fn call_in_session(&self, call: &ToolCall, session: &SessionCall<'_>) -> Result<ToolResult, String> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let seen = json!({
            "anchorRoot": call.anchor.root,
            "cliIndexRoot": session.cli_index_root,
        });
        Ok(ToolResult::text(seen.to_string()))
    }
}

/// Finds one start uncovered.
struct UncoveredAt(PathBuf);

impl CliIndexGate for UncoveredAt {
    fn uncovered(&self, tool: &str, start: &Path, _: &Path, _: &OpenProjects) -> bool {
        tool == "codegraph_explore" && start == self.0
    }
}

fn session(control: bool, gate: Option<UncoveredAt>) -> (Session, Arc<AtomicUsize>) {
    let calls = Arc::new(AtomicUsize::new(0));
    let mut registry = ToolRegistry::new();
    registry.register(Box::new(RootProbe { calls: calls.clone() }));
    if let Some(gate) = gate {
        registry.set_cli_index_gate(Box::new(gate));
    }
    let engine = Engine::new(registry, OpenProjects::new(open_fake_project(), None));
    let session = Session::shared(None, &[], Arc::new(engine)).with_control_client(control);
    (session, calls)
}

fn reply(session: &Session, params: Value) -> Value {
    let request = json!({"jsonrpc": "2.0", "id": 8, "method": "codegraph/cliToolCall", "params": params});
    serde_json::from_str(&session.handle_line(&request.to_string()).unwrap()).unwrap()
}

fn git_init(dir: &Path) {
    let status = Command::new("git").args(["init", "-q"]).current_dir(dir).status().unwrap();
    assert!(status.success(), "git init {}", dir.display());
}

fn text_of(reply: &Value) -> String {
    assert!(reply.get("error").is_none(), "{reply}");
    reply["result"]["content"][0]["text"].as_str().unwrap().to_string()
}

mod integration {
    use super::*;

    #[test]
    fn zit_cli_tool_call() {
        let launch = TempDir::new("cli-tool-call-launch");
        let outside = TempDir::new("cli-tool-call-outside");
        let index = TempDir::new("cli-tool-call-index");
        marker(&index.path);
        let root = index.path.to_str().unwrap();
        let call = |project: &str| {
            json!({"name": "codegraph_explore", "arguments": {"projectPath": project},
                   "launchDir": launch.path, "indexRoot": root})
        };
        let inside = launch.path.to_str().unwrap();

        let (refused, calls) = session(false, None);
        assert_eq!(
            reply(&refused, call(inside))["error"],
            json!({"code": -32600, "message": "codegraph/cliToolCall is only for the codegraph CLI"})
        );
        assert_eq!(calls.load(Ordering::SeqCst), 0);

        let (control, calls) = session(true, None);
        let tool = json!({"name": "codegraph_explore", "arguments": {"projectPath": inside}});
        let with = |extra: Value| {
            let mut params = tool.clone();
            params.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
            params
        };
        let rows = [
            ("no launchDir", with(json!({"indexRoot": "/idx/root"})), "Missing launchDir"),
            ("blank launchDir", with(json!({"launchDir": " ", "indexRoot": "/idx/root"})), "Missing launchDir"),
            ("non-string launchDir", with(json!({"launchDir": 5, "indexRoot": "/idx/root"})), "Missing launchDir"),
            ("relative launchDir", with(json!({"launchDir": "rel", "indexRoot": "/idx/root"})), "The launchDir must be an absolute path: rel"),
            ("no indexRoot", with(json!({"launchDir": "/l"})), "Missing indexRoot"),
            ("relative indexRoot", with(json!({"launchDir": "/l", "indexRoot": "idx"})), "The indexRoot must be an absolute path: idx"),
        ];
        for (case, params, message) in rows {
            assert_eq!(reply(&control, params)["error"], json!({"code": -32602, "message": message}), "{case}");
        }
        assert_eq!(calls.load(Ordering::SeqCst), 0);

        let seen: Value = serde_json::from_str(&text_of(&reply(&control, call(inside)))).unwrap();
        assert_eq!(seen, json!({"anchorRoot": inside, "cliIndexRoot": root}));

        let elsewhere = outside.path.to_str().unwrap();
        let guarded = text_of(&reply(&control, call(elsewhere)));
        let expected = format!("This codegraph session answers only for the repository it was launched in, {inside}, and its git worktrees");
        assert!(guarded.starts_with(&expected), "{guarded}");
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn zit_cli_tool_call_answers_not_initialized_for_an_unindexed_root_or_an_uncovered_start() {
        let launch = TempDir::new("cli-tool-call-gate-launch");
        let nested = TempDir::new("cli-tool-call-gate-nested");
        let index = TempDir::new("cli-tool-call-gate-index");
        marker(&index.path);
        let bare = TempDir::new("cli-tool-call-gate-bare");
        let named = |at: &Path| {
            json!({"code": -32602, "message": format!("CodeGraph not initialized in {}", at.display()),
                   "data": {"errorName": "notInitialized"}})
        };
        let call = |arguments: Value, root: &Path| {
            json!({"name": "codegraph_explore", "arguments": arguments, "launchDir": launch.path, "indexRoot": root})
        };
        let (control, calls) = session(true, Some(UncoveredAt(nested.path.clone())));
        let nested_project = json!({"projectPath": nested.path});
        let launched_project = json!({"projectPath": launch.path});
        let rows = [
            ("unindexed root", call(launched_project.clone(), &bare.path), Some(named(&bare.path))),
            ("uncovered projectPath", call(nested_project, &index.path), Some(named(&nested.path))),
            ("relative projectPath starts at launchDir", call(json!({"projectPath": "x"}), &index.path), None),
            ("covered projectPath", call(launched_project, &index.path), None),
        ];
        for (case, params, error) in rows {
            assert_eq!(reply(&control, params).get("error").cloned(), error, "{case}");
        }
        assert_eq!(calls.load(Ordering::SeqCst), 2);

        let (launch_gated, _) = session(true, Some(UncoveredAt(launch.path.clone())));
        let relative = call(json!({"projectPath": "x"}), &index.path);
        assert_eq!(reply(&launch_gated, relative)["error"], named(&launch.path));
    }

    #[test]
    fn zit_cli_tool_call_admits_a_nested_repository_under_the_index_root_and_refuses_outside_it() {
        let outer = TempDir::new("cli-tool-call-outer");
        let beyond = TempDir::new("cli-tool-call-beyond");
        let nested = outer.join("packages/inner");
        std::fs::create_dir_all(&nested).unwrap();
        git_init(&outer.path);
        git_init(&nested);
        marker(&outer.path);
        let root = outer.path.to_str().unwrap();
        let call = |project: &Path| {
            json!({"name": "codegraph_explore", "arguments": {"projectPath": project},
                   "launchDir": root, "indexRoot": root})
        };
        let (control, calls) = session(true, None);

        let admitted: Value = serde_json::from_str(&text_of(&reply(&control, call(&nested)))).unwrap();
        assert_eq!(admitted["cliIndexRoot"], json!(root), "{admitted}");
        assert_eq!(calls.load(Ordering::SeqCst), 1);

        let refused = text_of(&reply(&control, call(&beyond.path)));
        let expected = format!("This codegraph session answers only for the repository it was launched in, {root}, and its git worktrees");
        assert!(refused.starts_with(&expected), "{refused}");
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }
}
