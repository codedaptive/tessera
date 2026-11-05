use std::time::Duration;

use serde_json::{json, Value};

use super::builder_client_test_support::{script, LIMIT};
use super::BuilderClient;
use crate::sync::git::fake_git::temp_dir;
use crate::sync::{FenceKind, WatchSyncError};

fn sent_fence(kind: FenceKind) -> Value {
    let (done, observed) = std::sync::mpsc::channel();
    let worker = std::thread::spawn(move || {
        let dir = temp_dir("client-fence-wire");
        let wire = dir.join("request.json");
        let body = r#"printf '{"op":"ready","pid":%s}\n' $$
IFS= read -r line
printf '%s\n' "$line" > "$WIRE"
id=$(printf '%s' "$line" | sed -e 's/.*"id":\([0-9]*\).*/\1/')
printf '{"id":%s,"ok":true}\n' "$id"
while IFS= read -r line; do :; done"#;
        let (mut options, _) = script(body);
        options.envs.push(("WIRE".into(), wire.clone().into_os_string()));
        let client = BuilderClient::start(options);
        assert_eq!(client.fence("/x/r", kind), Ok(()));
        let sent = serde_json::from_slice(&std::fs::read(wire).unwrap()).unwrap();
        client.stop();
        let _ = done.send(sent);
    });
    let result = observed.recv_timeout(LIMIT);
    if !matches!(result, Err(std::sync::mpsc::RecvTimeoutError::Timeout)) {
        worker.join().unwrap();
    }
    result.expect("fence wire scenario exceeded the hang guard")
}

#[test]
fn client_fence_index_omits_kind_on_the_wire() {
    // Fork client.ts:181-183.
    assert_eq!(sent_fence(FenceKind::Index), json!({"id": 1, "op": "fence", "root": "/x/r"}));
}

#[test]
fn client_fence_release_sends_release_kind_on_the_wire() {
    // Fork client.ts:181-183.
    assert_eq!(sent_fence(FenceKind::Release), json!({"id": 1, "op": "fence", "root": "/x/r", "kind": "release"}));
}

#[test]
fn client_fence_fails_when_builder_does_not_come_up() {
    // Fork client.ts:181-183, 449-450.
    let (mut options, _) = script("while IFS= read -r line; do :; done");
    options.timings.up_wait = Duration::from_millis(1);
    let client = BuilderClient::start(options);
    assert_eq!(client.fence("/x/r", FenceKind::Index), Err(WatchSyncError::Failed("the index builder is not running".into())));
    client.stop();
}
