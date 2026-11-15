use super::builder_client_test_support::script;
use super::BuilderClient;
use ::watch_sync::WatchSyncError;

/// A builder answering the first request with `answer` (its id is 1).
fn answering(answer: &str) -> BuilderClient {
    let body = format!(r#"printf '{{"op":"ready","pid":1}}\n'; read -r line; printf '%s\n' '{answer}'; read -r line"#);
    BuilderClient::start(script(&body).0)
}

mod integration {
    use super::*;

    #[test]
    fn the_count_of_files_changed_is_the_answer() {
        assert_eq!(answering(r#"{"id":1,"ok":true,"result":{"filesChanged":4}}"#).sync("/x/r"), Ok(4));
    }

    #[test]
    fn a_reply_without_a_count_is_zero() {
        assert_eq!(answering(r#"{"id":1,"ok":true}"#).sync("/x/r"), Ok(0));
    }

    // S-139 carries the not-held type and message through BuilderClient::sync.
    #[test]
    fn a_failure_keeps_its_message() {
        let answer = answering(r#"{"id":1,"ok":false,"error":"/x/r is not held by the index builder","errorName":"NotHeldError"}"#).sync("/x/r");
        assert_eq!(answer, Err(WatchSyncError::NotHeld("/x/r is not held by the index builder".into())));
    }
}
