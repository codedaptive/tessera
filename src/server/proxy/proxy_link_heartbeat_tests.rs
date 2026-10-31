use super::test_out::{fallback, SharedOut};
use super::ProxyLink;

#[test]
fn returns_while_the_link_is_free() {
    let link = ProxyLink::new(fallback(), Box::new(SharedOut::default()));
    link.heartbeat();
    link.heartbeat();
}
