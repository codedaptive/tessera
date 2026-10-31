use super::{BotRequest, BotVerb};
use std::path::PathBuf;

#[test]
fn a_request_holds_its_verb_and_socket() {
    let request = BotRequest {
        verb: BotVerb::Ping,
        socket: Some(PathBuf::from("/tmp/s.sock")),
    };
    assert_eq!(request.verb, BotVerb::Ping);
    assert_eq!(request.socket, Some(PathBuf::from("/tmp/s.sock")));
}
