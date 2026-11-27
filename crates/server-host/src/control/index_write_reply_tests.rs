use super::index_write_reply::index_write_reply;
use serde_json::{json, Value};
use std::io::{self, Cursor, Write};
use std::path::Path;

struct FailingWriter;
impl Write for FailingWriter {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> { Err(io::Error::other("write failed")) }
    fn flush(&mut self) -> io::Result<()> { Ok(()) }
}

#[test]
fn zut_index_write_reply_sends_the_request_and_returns_the_reply_with_its_id() {
    let seeded = json!({"id":"seed","result":{"routed":true,"result":{"kind":"noSibling"}}});
    let rows: [(&str, &str, Option<Value>); 6] = [
        ("reply", "{\"id\":\"seed\",\"result\":{\"routed\":true,\"result\":{\"kind\":\"noSibling\"}}}\n", Some(seeded.clone())),
        ("skips notifications and other ids", "{\"method\":\"codegraph/indexWriteEvent\"}\n{\"id\":\"sync\",\"result\":{}}\n{\"id\":\"seed\",\"result\":{\"routed\":true,\"result\":{\"kind\":\"noSibling\"}}}\n", Some(seeded)),
        ("error reply", "{\"id\":\"seed\",\"error\":{\"message\":\"boom\"}}\n", Some(json!({"id":"seed","error":{"message":"boom"}}))),
        ("end before the reply", "{\"id\":\"other\"}\n", None),
        ("nothing", "", None),
        ("not JSON", "not json\n{\"id\":\"seed\",\"result\":{}}\n", None),
    ];
    for (name, input, expected) in rows {
        let mut output = Vec::new();
        assert_eq!(index_write_reply(Cursor::new(input.as_bytes()), &mut output, "seed", Path::new("/r")), expected, "{name}");
        let lines: Vec<Value> = std::str::from_utf8(&output).unwrap().lines().map(|line| serde_json::from_str(line).unwrap()).collect();
        assert_eq!(lines, vec![json!({"codegraph_client":1,"control":1,"pid":std::process::id(),"hostPid":null}), json!({"jsonrpc":"2.0","id":"seed","method":"codegraph/indexWrite","params":{"op":"seed","root":"/r"}})], "{name}");
    }
    assert_eq!(index_write_reply(Cursor::new(b"{\"id\":\"seed\"}\n"), FailingWriter, "seed", Path::new("/r")), None, "write failure");
}
