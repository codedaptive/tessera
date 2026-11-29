use super::symbol_answer::SymbolAnswer;
use super::symbols_in_answer::SymbolsInAnswer;

#[test]
fn zut_symbols_in_answer_to_json() {
    let widget = SymbolAnswer {
        id: "a.rs::Widget".into(),
        name: "Widget".into(),
        kind: "struct".into(),
        file: "a.rs".into(),
        start_line: 1,
        end_line: 2,
        start_byte: Some(0),
        end_byte: Some(17),
        hash: "abc123".into(),
        stale: false,
        source: Some("struct Widget {}".into()),
    };
    let work = SymbolAnswer {
        id: "a.rs::Widget::work".into(),
        name: "work".into(),
        kind: "method".into(),
        start_line: 4,
        end_line: 4,
        start_byte: None,
        end_byte: None,
        ..widget.clone()
    };
    let fresh = SymbolsInAnswer {
        file: "a.rs".into(),
        hash: "abc123".into(),
        stale: false,
        symbols: vec![widget, work],
    };
    let stale = SymbolsInAnswer {
        file: "new.rs".into(),
        hash: "def456".into(),
        stale: true,
        symbols: vec![],
    };
    let cases: &[(&str, &SymbolsInAnswer, &str)] = &[
        (
            "fresh with two symbols",
            &fresh,
            r#"{"file":"a.rs","hash":"abc123","symbols":[{"id":"a.rs::Widget","name":"Widget","kind":"struct","start_line":1,"end_line":2,"start_byte":0,"end_byte":17},{"id":"a.rs::Widget::work","name":"work","kind":"method","start_line":4,"end_line":4}]}"#,
        ),
        (
            "stale with no symbols",
            &stale,
            r#"{"file":"new.rs","hash":"def456","stale":true,"symbols":[]}"#,
        ),
    ];
    for &(name, answer, expected) in cases {
        assert_eq!(
            serde_json::to_string(&answer.to_json()).unwrap(),
            expected,
            "{name}"
        );
    }
}
