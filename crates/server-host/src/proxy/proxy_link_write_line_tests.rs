use super::test_out::{fallback, SharedOut};
use super::ProxyLink;

#[test]
fn writes_whole_lines() {
    let out = SharedOut::default();
    let link = ProxyLink::new(fallback(), Box::new(out.clone()));
    link.write_line("{\"a\":1}");
    link.write_line("{\"b\":2}");
    assert_eq!(out.lines(), ["{\"a\":1}", "{\"b\":2}"]);
}
