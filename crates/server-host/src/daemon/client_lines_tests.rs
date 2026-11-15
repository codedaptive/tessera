use super::client_lines::ClientLines;
use std::io::{self, BufRead, Read};
use std::sync::mpsc;

#[test]
fn zut_closed_channel_is_empty_input() {
    let (sender, receiver) = mpsc::channel();
    drop(sender);
    let mut lines = ClientLines { lines: receiver, chunk: Vec::new(), consumed: 0 };
    let mut bytes = Vec::new();

    assert_eq!(lines.read_to_end(&mut bytes).unwrap(), 0);
    assert_eq!(bytes, b"");
}

#[test]
fn zut_chunks_preserve_non_utf8_and_unterminated_final_line() {
    let (sender, receiver) = mpsc::channel();
    sender.send(Ok(b"\xff\n".to_vec())).unwrap();
    sender.send(Ok(b"last\xfe".to_vec())).unwrap();
    drop(sender);
    let mut lines = ClientLines { lines: receiver, chunk: Vec::new(), consumed: 0 };
    let mut bytes = Vec::new();

    assert_eq!(lines.read_to_end(&mut bytes).unwrap(), 7);
    assert_eq!(bytes, b"\xff\nlast\xfe");
}

#[test]
fn zut_forwarded_error_is_returned_by_read() {
    let (sender, receiver) = mpsc::channel();
    sender.send(Err(io::Error::new(io::ErrorKind::InvalidData, "broken input"))).unwrap();
    drop(sender);
    let mut lines = ClientLines { lines: receiver, chunk: Vec::new(), consumed: 0 };

    assert_eq!(lines.read(&mut [0; 1]).unwrap_err().kind(), io::ErrorKind::InvalidData);
}

#[test]
fn zut_consume_retains_remainder_and_resets_at_chunk_end() {
    let (sender, receiver) = mpsc::channel();
    sender.send(Ok(b"abc\n".to_vec())).unwrap();
    sender.send(Ok(b"next\n".to_vec())).unwrap();
    drop(sender);
    let mut lines = ClientLines { lines: receiver, chunk: Vec::new(), consumed: 0 };

    assert_eq!(lines.fill_buf().unwrap(), b"abc\n");
    lines.consume(2);
    assert_eq!(lines.fill_buf().unwrap(), b"c\n");
    lines.consume(10);
    assert_eq!(lines.fill_buf().unwrap(), b"next\n");
    lines.consume(10);
    assert_eq!(lines.fill_buf().unwrap(), b"");
}
