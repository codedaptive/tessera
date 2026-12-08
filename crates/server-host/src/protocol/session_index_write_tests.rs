use super::Session;
use crate::builder::{ProjectBuilder, ProjectEnsureOutcome};
use ::builder::{SeedOutcome, SyncAnswer};
use crate::engine::Engine;
use ::server_core::projects::{open_fake_project, OpenProjects};
use ::server_core::protocol::ToolRegistry;
use ::watch_sync::WatchSyncError;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

struct FakeBuilder {
    answer: Option<Result<Option<SyncAnswer>, WatchSyncError>>,
    seed_answer: Option<SeedOutcome>,
    roots: Mutex<Vec<PathBuf>>,
}

impl ProjectBuilder for FakeBuilder {
    fn ensure(&self, _: &Path, _: &Path) -> ProjectEnsureOutcome { ProjectEnsureOutcome::None { worktree: None, unbuilt: None } }
    fn release(&self, _: &Path) {}
    fn stop(&self) {}
    fn sync(&self, root: &Path) -> Option<Result<Option<SyncAnswer>, WatchSyncError>> {
        self.roots.lock().unwrap().push(root.to_owned());
        self.answer.clone()
    }
    fn seed(&self, project_path: &Path) -> Option<SeedOutcome> {
        self.roots.lock().unwrap().push(project_path.to_owned());
        self.seed_answer.clone()
    }
}

fn session(builder: Option<Arc<FakeBuilder>>) -> Session {
    let engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None));
    let engine = match builder { Some(builder) => engine.with_builder(builder), None => engine };
    Session::shared(None, &[], Arc::new(engine)).with_control_client(true)
}

fn builder(answer: Option<Result<Option<SyncAnswer>, WatchSyncError>>) -> Arc<FakeBuilder> {
    Arc::new(FakeBuilder { answer, seed_answer: None, roots: Mutex::new(Vec::new()) })
}

fn seed_builder(seed_answer: Option<SeedOutcome>) -> Arc<FakeBuilder> {
    Arc::new(FakeBuilder { answer: None, seed_answer, roots: Mutex::new(Vec::new()) })
}

fn reply(session: &Session, params: Value) -> Value {
    let request = json!({"jsonrpc":"2.0","id":3,"method":"codegraph/indexWrite","params":params});
    serde_json::from_str(&session.handle_line(&request.to_string()).unwrap()).unwrap()
}

mod integration {
    use super::*;

    #[test]
    fn zit_a_connection_without_the_control_hello_is_refused_and_the_builder_is_not_asked() {
        let builder = builder(Some(Ok(None)));
        let engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None))
            .with_builder(builder.clone());
        let session = Session::shared(None, &[], Arc::new(engine));
        assert_eq!(
            reply(&session, json!({"root":"/r", "op":"sync"}))["error"],
            json!({"code":-32600,"message":"codegraph/indexWrite is only for the codegraph CLI"})
        );
        assert!(builder.roots.lock().unwrap().is_empty());
    }

    #[test]
    fn zit_missing_blank_and_non_string_roots_are_invalid() {
        let session = session(None);
        for params in [json!({"op":"sync"}), json!({"op":"sync","root":" "}), json!({"op":"sync","root":5})] {
            assert_eq!(reply(&session, params)["error"], json!({"code":-32602,"message":"Missing root"}));
        }
    }

    #[test]
    fn zit_relative_root_is_invalid() {
        assert_eq!(reply(&session(None), json!({"root":"relative","op":"sync"}))["error"], json!({"code":-32602,"message":"The root must be an absolute path: relative"}));
    }

    #[test]
    fn zit_missing_or_unknown_op_is_invalid() {
        let session = session(None);
        for (params, message) in [(json!({"root":"/r"}), "Unknown op: undefined"), (json!({"root":"/r","op":"bogus"}), "Unknown op: bogus"), (json!({}), "Unknown op: undefined"), (Value::Null, "Unknown op: undefined")] {
            assert_eq!(reply(&session, params)["error"], json!({"code":-32602,"message":message}));
        }
    }

    #[test]
    fn zit_index_op_does_not_ask_builder() {
        let builder = builder(Some(Ok(None)));
        assert_eq!(reply(&session(Some(builder.clone())), json!({"root":"/r","op":"index"}))["result"], json!({"routed":false,"reason":"this server routes only sync and seed"}));
        assert!(builder.roots.lock().unwrap().is_empty());
    }

    #[test]
    fn zit_no_builder_is_not_routed() {
        assert_eq!(reply(&session(None), json!({"root":"/r","op":"sync"}))["result"], json!({"routed":false,"reason":"the server has no index builder"}));
    }

    #[test]
    fn zit_sync_uses_requested_root_without_session_anchor() {
        let builder = builder(Some(Ok(None)));
        assert_eq!(reply(&session(Some(builder.clone())), json!({"root":"/r","op":"sync"}))["result"], json!({"routed":true,"result":{"filesChanged":0}}));
        assert_eq!(*builder.roots.lock().unwrap(), vec![PathBuf::from("/r")]);
    }

    #[test]
    fn zit_contention_is_a_named_error() {
        let builder = builder(Some(Err(WatchSyncError::LockUnavailable("held".into()))));
        assert_eq!(reply(&session(Some(builder)), json!({"root":"/r","op":"sync"}))["error"], json!({"code":-32603,"message":"held","data":{"errorName":"LockUnavailableError"}}));
    }

    #[test]
    fn zit_failure_is_a_named_error() {
        let builder = builder(Some(Err(WatchSyncError::Failed("x".into()))));
        assert_eq!(reply(&session(Some(builder)), json!({"root":"/r","op":"sync"}))["error"], json!({"code":-32603,"message":"x","data":{"errorName":"Error"}}));
    }

    #[test]
    fn zit_stopped_builder_is_not_routed() {
        assert_eq!(reply(&session(Some(builder(None))), json!({"root":"/r","op":"sync"}))["result"], json!({"routed":false,"reason":"the index builder is not running"}));
    }

    #[test]
    fn zit_seed_is_routed_with_the_builders_outcome() {
        let rows = [
            ("seeded", Some(SeedOutcome::Seeded { root: "/r".into() }), json!({"routed":true,"result":{"kind":"seeded","root":"/r"}})),
            ("failed", Some(SeedOutcome::Failed { message: "no copy".into() }), json!({"routed":true,"result":{"kind":"failed","message":"no copy"}})),
            ("not running", None, json!({"routed":false,"reason":"the index builder is not running"})),
        ];
        for (case, answer, expected) in rows {
            let builder = seed_builder(answer);
            assert_eq!(reply(&session(Some(builder.clone())), json!({"root":"/r","op":"seed"}))["result"], expected, "{case}");
            assert_eq!(*builder.roots.lock().unwrap(), vec![PathBuf::from("/r")], "{case}");
        }
    }
}
