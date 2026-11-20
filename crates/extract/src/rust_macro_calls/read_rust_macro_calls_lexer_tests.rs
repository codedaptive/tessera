//! Lexical and source-position tests for macro-body calls.

use super::{read_rust_macro_calls, MacroCall};

#[test]
fn ignores_escaped_strings_raw_and_byte_strings() {
    let source = r####"m!("fake() \" more()"; r#"raw()"#; r##"raw2() "# still()"##; b"byte()"; br#"raw_byte()"#; real());"####;
    let calls = read_rust_macro_calls(source);
    assert_eq!(
        calls
            .iter()
            .map(|call| call.name.as_str())
            .collect::<Vec<_>>(),
        ["real"]
    );
}

#[test]
fn distinguishes_char_literals_from_lifetimes() {
    let source = r"m!('('; '\''; b'x'; takes::<'a>(value); after());";
    let calls = read_rust_macro_calls(source);
    assert_eq!(
        calls
            .iter()
            .map(|call| call.name.as_str())
            .collect::<Vec<_>>(),
        ["takes", "after"]
    );
}

#[test]
fn ignores_line_nested_block_and_doc_comments() {
    let source = "m!(before(); // fake()\n /* outer() /* nested() */ still_fake() */\n /// doc_fake()\n //! inner_doc_fake()\n after());";
    let calls = read_rust_macro_calls(source);
    assert_eq!(
        calls
            .iter()
            .map(|call| call.name.as_str())
            .collect::<Vec<_>>(),
        ["before", "after"]
    );
}

#[test]
fn positions_use_utf16_columns_and_utf8_bytes_at_the_call_head() {
    let source = "é😀 m!(first());\n  m!(second());";
    assert_eq!(
        read_rust_macro_calls(source),
        vec![
            MacroCall {
                name: "first".into(),
                line: 1,
                column: 7,
                byte: 10
            },
            MacroCall {
                name: "second".into(),
                line: 2,
                column: 5,
                byte: 25
            },
        ]
    );
}

#[test]
fn chain_calls_share_the_head_and_other_calls_are_byte_ordered() {
    let source = "m!(Foo::new().add(p).build(); later());";
    let mut calls = read_rust_macro_calls(source);
    assert!(calls.windows(2).all(|pair| pair[0].byte <= pair[1].byte));
    calls.sort_by(|a, b| (a.byte, &a.name).cmp(&(b.byte, &b.name)));
    assert_eq!(
        calls,
        vec![
            MacroCall {
                name: "Foo::new".into(),
                line: 1,
                column: 3,
                byte: 3
            },
            MacroCall {
                name: "Foo::new().add".into(),
                line: 1,
                column: 3,
                byte: 3
            },
            MacroCall {
                name: "build".into(),
                line: 1,
                column: 3,
                byte: 3
            },
            MacroCall {
                name: "later".into(),
                line: 1,
                column: 30,
                byte: 30
            },
        ]
    );
}
