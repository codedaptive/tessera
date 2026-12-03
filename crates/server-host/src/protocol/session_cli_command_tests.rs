use super::session_builder_support_tests::marker;
use super::Session;
use crate::engine::Engine;
use ::server_core::projects::{open_fake_project, OpenProjects};
use ::server_core::protocol::{CliCommand, CliCommandAnswer, CliCommandCall, ToolRegistry};
use ::shared::test_repo::TempDir;
use serde_json::{json, Value};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

/// Answers with the request it was given and whether it has a fresh-sync handle, and counts its calls.
struct RequestProbe {
    calls: Arc<AtomicUsize>,
}

impl CliCommand for RequestProbe {
    fn answer(&self, call: &CliCommandCall<'_>) -> CliCommandAnswer {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let request = call.request;
        CliCommandAnswer {
            stdout: format!("{} {:?} {}\n", request.command, request.args, request.index_root.display()),
            stderr: format!("fresh sync: {}\n", call.fresh_sync.is_some()),
            exit_code: 3,
        }
    }
}

fn session(control: bool) -> (Session, Arc<AtomicUsize>) {
    let calls = Arc::new(AtomicUsize::new(0));
    let mut registry = ToolRegistry::new();
    registry.register_cli_command("callers", Box::new(RequestProbe { calls: calls.clone() }));
    let engine = Engine::new(registry, OpenProjects::new(open_fake_project(), None));
    (Session::shared(None, &[], Arc::new(engine)).with_control_client(control), calls)
}

fn reply(session: &Session, params: Value) -> Value {
    let request = json!({"jsonrpc": "2.0", "id": 9, "method": "codegraph/cliCommand", "params": params});
    serde_json::from_str(&session.handle_line(&request.to_string()).unwrap()).unwrap()
}

mod integration {
    use super::*;

    #[test]
    fn zit_cli_command() {
        let index = TempDir::new("cli-command-index");
        marker(&index.path);
        let bare = TempDir::new("cli-command-bare");
        let root = index.path.to_str().unwrap();
        let request = |command: &str, index_root: &str| {
            json!({"command": command, "args": ["main"], "launchDir": "/launch", "indexRoot": index_root})
        };

        let (refused, calls) = session(false);
        assert_eq!(
            reply(&refused, request("callers", root))["error"],
            json!({"code": -32600, "message": "codegraph/cliCommand is only for the codegraph CLI"})
        );

        let (control, control_calls) = session(true);
        let bare_root = bare.path.to_str().unwrap();
        let rows = [
            ("no launchDir", json!({"command": "callers", "args": [], "indexRoot": root}), "Missing launchDir"),
            ("relative indexRoot", json!({"command": "callers", "args": [], "launchDir": "/l", "indexRoot": "r"}),
                "The indexRoot must be an absolute path: r"),
            ("unknown command", request("nope", root), "Unknown CLI command: nope"),
        ];
        for (case, params, message) in rows {
            assert_eq!(reply(&control, params)["error"], json!({"code": -32602, "message": message}), "{case}");
        }
        let no_args = json!({"command": "callers", "launchDir": "/l", "indexRoot": root});
        let invalid = reply(&control, no_args)["error"]["message"].as_str().unwrap().to_string();
        assert!(invalid.starts_with("Invalid params: "), "{invalid}");
        assert_eq!(
            reply(&control, request("callers", bare_root))["error"],
            json!({"code": -32602, "message": format!("CodeGraph not initialized in {bare_root}"),
                   "data": {"errorName": "notInitialized"}})
        );
        assert_eq!(control_calls.load(Ordering::SeqCst) + calls.load(Ordering::SeqCst), 0);

        assert_eq!(
            reply(&control, request("callers", root))["result"],
            json!({"stdout": format!("callers [\"main\"] {root}\n"), "stderr": "fresh sync: false\n", "exitCode": 3})
        );
        assert_eq!(control_calls.load(Ordering::SeqCst), 1);
    }
}
