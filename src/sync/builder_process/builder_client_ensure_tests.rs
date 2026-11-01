use super::builder_client_test_support::{script, ANSWERING};
use super::BuilderClient;
use crate::sync::EnsureOutcome;

#[test]
fn a_ready_answer_is_held_for_a_restarted_builder() {
    let (options, _) = script(ANSWERING);
    let client = BuilderClient::start(options);
    assert_eq!(client.ensure("/x/r", Some("/x")), EnsureOutcome::Ready { root: "/x/r".into() });
    assert_eq!(client.shared.lock().held.get("/x/r"), Some(&"/x/r".to_string()));
}

#[test]
fn an_unreadable_answer_is_none() {
    let reply = r#"printf '{"op":"ready","pid":1}\n'; read -r line; printf '{"id":1,"ok":true,"result":{"kind":"odd"}}\n'; read -r line"#;
    let (options, logged) = script(reply);
    let client = BuilderClient::start(options);
    assert_eq!(client.ensure("/x/r", None), EnsureOutcome::NoIndex {});
    assert!(logged.wait_for("ensure of /x/r failed: an unreadable answer", 1));
    assert!(client.shared.lock().held.is_empty());
}
