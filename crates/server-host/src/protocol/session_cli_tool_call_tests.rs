use super::Session;
use crate::engine::Engine;
use ::server_core::projects::{open_fake_project, OpenProjects};
use ::server_core::protocol::{SessionCall, Tool, ToolCall, ToolRegistry, ToolResult};
use ::shared::test_repo::TempDir;
use serde_json::{json, Value};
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

fn session(control: bool) -> (Session, Arc<AtomicUsize>) {
    let calls = Arc::new(AtomicUsize::new(0));
    let mut registry = ToolRegistry::new();
    registry.register(Box::new(RootProbe { calls: calls.clone() }));
    let engine = Engine::new(registry, OpenProjects::new(open_fake_project(), None));
    let session = Session::shared(None, &[], Arc::new(engine)).with_control_client(control);
    (session, calls)
}

fn reply(session: &Session, params: Value) -> Value {
    let request = json!({"jsonrpc": "2.0", "id": 8, "method": "codegraph/cliToolCall", "params": params});
    serde_json::from_str(&session.handle_line(&request.to_string()).unwrap()).unwrap()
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
        let call = |project: &str| {
            json!({"name": "codegraph_explore", "arguments": {"projectPath": project},
                   "launchDir": launch.path, "indexRoot": "/idx/root"})
        };
        let inside = launch.path.to_str().unwrap();

        let (refused, calls) = session(false);
        assert_eq!(
            reply(&refused, call(inside))["error"],
            json!({"code": -32600, "message": "codegraph/cliToolCall is only for the codegraph CLI"})
        );
        assert_eq!(calls.load(Ordering::SeqCst), 0);

        let (control, calls) = session(true);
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
        assert_eq!(seen, json!({"anchorRoot": inside, "cliIndexRoot": "/idx/root"}));

        let elsewhere = outside.path.to_str().unwrap();
        let guarded = text_of(&reply(&control, call(elsewhere)));
        let expected = format!("This codegraph session answers only for the repository it was launched in, {inside}, and its git worktrees");
        assert!(guarded.starts_with(&expected), "{guarded}");
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }
}
