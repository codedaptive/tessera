use std::sync::{mpsc, Arc};
use std::time::Duration;

use serde_json::json;

use super::builder_client_test_support::{script, ANSWERING, LIMIT};
use super::BuilderClient;
use ::repo_state::git::fake_git::temp_dir;

mod integration {
    use super::*;

    #[test]
    fn client_unfence_returns_without_waiting_for_a_down_builder() {
        // Fork client.ts:207-208. The child never says ready; up_wait exceeds the hang guard.
        let (mut options, _) = script("while IFS= read -r line; do :; done");
        options.timings.up_wait = Duration::from_secs(120);
        let client = Arc::new(BuilderClient::start(options));
        let worker_client = client.clone();
        let (done, observed) = mpsc::channel();
        let worker = std::thread::spawn(move || {
            worker_client.unfence("/x/r");
            let _ = done.send(());
        });
        let completed = observed.recv_timeout(LIMIT);
        client.stop();
        worker.join().unwrap();
        assert!(completed.is_ok(), "unfence must not wait for the builder to come up");
    }

    #[test]
    fn client_unfence_sends_its_request_and_ignores_a_refusal() {
        // Fork client.ts:209-213.
        let (done, observed) = mpsc::channel();
        let worker = std::thread::spawn(move || {
            let dir = temp_dir("client-unfence-wire");
            let wire = dir.join("request.json");
            let body = ANSWERING.replace(
                "  case \"$line\" in",
                r#"  case "$line" in
    *'"op":"unfence"'*) printf '%s\n' "$line" > "$WIRE"; printf '{"id":%s,"ok":false,"error":"refused","errorName":"Error"}\n' "$id";;"#,
            );
            let (mut options, _) = script(&body);
            options.envs.push(("WIRE".into(), wire.clone().into_os_string()));
            let client = BuilderClient::start(options);
            client.ensure("/x/r", None);
            client.unfence("/x/r");
            let sent: serde_json::Value = serde_json::from_slice(&std::fs::read(wire).unwrap()).unwrap();
            client.stop();
            let _ = done.send(sent);
        });
        let sent = observed.recv_timeout(LIMIT);
        if !matches!(sent, Err(mpsc::RecvTimeoutError::Timeout)) {
            worker.join().unwrap();
        }
        assert_eq!(sent.expect("unfence scenario exceeded the hang guard"), json!({"id": 2, "op": "unfence", "root": "/x/r"}));
    }
}
