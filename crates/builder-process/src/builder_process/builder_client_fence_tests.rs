use std::sync::mpsc;

use serde_json::{json, Value};

use super::builder_client_test_support::{script, LIMIT};
use super::BuilderClient;
use ::builder::FenceKind;
use ::repo_state::git::fake_git::temp_dir;
use ::watch_sync::WatchSyncError;

/// A builder that writes the first request it reads to `$WIRE` and answers it with `answer` (`%s` is its id).
fn one_answer(answer: &str) -> String {
    format!(
        r#"printf '{{"op":"ready","pid":%s}}\n' $$
IFS= read -r line
printf '%s\n' "$line" > "$WIRE"
id=$(printf '%s' "$line" | sed -e 's/.*"id":\([0-9]*\).*/\1/')
printf '{answer}\n' "$id"
while IFS= read -r line; do :; done"#
    )
}

/// The fence's result and the request line the builder read, under the hang guard.
fn fence_on(answer: &str, kind: FenceKind) -> (Result<(), WatchSyncError>, Value) {
    let body = one_answer(answer);
    let (done, observed) = mpsc::channel();
    let worker = std::thread::spawn(move || {
        let dir = temp_dir("client-fence-wire");
        let wire = dir.join("request.json");
        let (mut options, _) = script(&body);
        options.envs.push(("WIRE".into(), wire.clone().into_os_string()));
        let client = BuilderClient::start(options);
        let result = client.fence("/x/r", kind);
        let sent = serde_json::from_slice(&std::fs::read(wire).unwrap()).unwrap();
        client.stop();
        let _ = done.send((result, sent));
    });
    let outcome = observed.recv_timeout(LIMIT);
    if !matches!(outcome, Err(mpsc::RecvTimeoutError::Timeout)) {
        worker.join().unwrap();
    }
    outcome.expect("fence scenario exceeded the hang guard")
}

mod integration {
    use super::*;

    #[test]
    fn client_fence_index_omits_kind_on_the_wire() {
        // Fork client.ts:180-182.
        let (result, sent) = fence_on(r#"{"id":%s,"ok":true}"#, FenceKind::Index);
        assert_eq!(result, Ok(()));
        assert_eq!(sent, json!({"id": 1, "op": "fence", "root": "/x/r"}));
    }

    #[test]
    fn client_fence_release_sends_release_kind_on_the_wire() {
        // Fork client.ts:180-182.
        let (result, sent) = fence_on(r#"{"id":%s,"ok":true}"#, FenceKind::Release);
        assert_eq!(result, Ok(()));
        assert_eq!(sent, json!({"id": 1, "op": "fence", "root": "/x/r", "kind": "release"}));
    }

    #[test]
    fn client_fence_keeps_the_builders_refusal_message() {
        // Fork client.ts:177-178.
        let refusal = r#"{"id":%s,"ok":false,"error":"Another index rebuild is already in progress.","errorName":"Error"}"#;
        let (result, _) = fence_on(refusal, FenceKind::Index);
        assert_eq!(result, Err(WatchSyncError::Failed("Another index rebuild is already in progress.".into())));
    }
}
