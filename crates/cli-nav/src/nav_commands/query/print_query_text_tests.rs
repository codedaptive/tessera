use super::print_query_text;
use ::cli_support::{Glyphs, ANSI_COLORS, ASCII_GLYPHS, UNICODE_GLYPHS};
use ::search::search::rank::SearchResult;
use ::store::{IndexCompletion, LayerId, LayerState};
use serde_json::json;

/// The one layer most rows are read from: its `Index:` line is `INDEX`.
fn states() -> Vec<LayerState> {
    vec![LayerState {
        layer: LayerId::new("/repo/.tessera/tessera.db"),
        recorded_revision: Some("abc".to_string()),
        writes: 4,
        completion: IndexCompletion::Complete,
    }]
}

const INDEX: &str = "Index: abc write 4\n";

fn hit(name: &str, kind: &str, path: &str, line: u32, signature: Option<&str>) -> SearchResult {
    let mut node = json!({
        "id": name, "kind": kind, "name": name, "qualifiedName": name, "filePath": path,
        "language": "typescript", "startLine": line, "endLine": line, "startColumn": 0, "endColumn": 0, "updatedAt": 0,
    });
    if let Some(signature) = signature {
        node["signature"] = json!(signature);
    }
    SearchResult { node: serde_json::from_value(node).unwrap(), score: 1.0 }
}

fn print_with(results: &[SearchResult], cut_at: Option<f64>, glyphs: &Glyphs) -> String {
    let mut out = Vec::new();
    print_query_text("q", results, cut_at, &[], &states(), glyphs, &mut out).unwrap();
    String::from_utf8(out).unwrap()
}

#[test]
fn color_query_result_paints_each_fork_span() {
    let g = Glyphs { colors: ANSI_COLORS, ..UNICODE_GLYPHS };
    assert_eq!(print_with(&[hit("parse", "function", "a.ts", 3, Some("(s)"))], Some(1.0), &g), format!("\x1b[1m\nSearch Results for \"q\":\n\x1b[0m\n\x1b[36mfunction    \x1b[0m\x1b[37mparse\x1b[0m\n\x1b[2m  a.ts:3\x1b[0m\n\x1b[2m  (s)\x1b[0m\n\n\x1b[2mResults truncated at 1; pass --limit to widen.\x1b[0m\n\n{INDEX}"));
}

#[test]
fn color_query_miss_paints_only_info_glyph() {
    let g = Glyphs { colors: ANSI_COLORS, ..UNICODE_GLYPHS };
    assert_eq!(print_with(&[], None, &g), format!("\x1b[34m{}\x1b[0m No results found for \"q\"\n\n{INDEX}", g.info));
}

#[test]
fn print_query_text_is_the_fork_answer_then_one_blank_line_and_the_state() {
    let lex = [
        hit("parseToken", "function", "src/lex.ts", 12, Some("(text: string): Token")),
        hit("Lexer", "class", "src/lex.ts", 3, None),
    ];
    let padded = [hit("File", "file", "a.ts", 0, None), hit("Member", "enum_member", "a.ts", 2, None)];
    let one = [hit("p", "function", "a.ts", 1, None)];
    let rows: [(&str, &[SearchResult], Option<f64>, String); 5] = [
        (
            "kind, name, location and the signature when present",
            &lex,
            None,
            format!(
                "\nSearch Results for \"q\":\n\n\
                 function    parseToken\n  src/lex.ts:12\n  (text: string): Token\n\n\
                 class       Lexer\n  src/lex.ts:3\n\n{INDEX}"
            ),
        ),
        (
            "the location always carries the line and every kind is padded to twelve",
            &padded,
            None,
            format!("\nSearch Results for \"q\":\n\nfile        File\n  a.ts:0\n\nenum_member Member\n  a.ts:2\n\n{INDEX}"),
        ),
        (
            "a cut ends the list with the truncation line",
            &one,
            Some(1.0),
            format!("\nSearch Results for \"q\":\n\nfunction    p\n  a.ts:1\n\nResults truncated at 1; pass --limit to widen.\n\n{INDEX}"),
        ),
        ("no results is one info line", &[], None, format!("{} No results found for \"q\"\n\n{INDEX}", UNICODE_GLYPHS.info)),
        // `query -l 0` cuts every hit: the fork still only says there are none.
        ("no results is one info line even when cut", &[], Some(0.0), format!("{} No results found for \"q\"\n\n{INDEX}", UNICODE_GLYPHS.info)),
    ];
    for (name, results, cut_at, expected) in rows {
        assert_eq!(print_with(results, cut_at, &UNICODE_GLYPHS), expected, "{name}");
    }
    assert_eq!(print_with(&[], None, &ASCII_GLYPHS), format!("{} No results found for \"q\"\n\n{INDEX}", ASCII_GLYPHS.info));
}

#[test]
fn stale_lines_come_before_the_index_lines_one_per_layer_top_first() {
    let layers = vec![
        LayerState {
            layer: LayerId::new("/wt/.tessera/tessera.db"),
            recorded_revision: None,
            writes: 2,
            completion: IndexCompletion::Complete,
        },
        states().remove(0),
    ];
    let stale = ["src/lex.ts".to_string(), "src/b.ts".to_string()];
    let mut out = Vec::new();
    print_query_text("q", &[hit("p", "function", "src/lex.ts", 1, None)], None, &stale, &layers, &UNICODE_GLYPHS, &mut out)
        .unwrap();
    assert_eq!(
        String::from_utf8(out).unwrap(),
        "\nSearch Results for \"q\":\n\nfunction    p\n  src/lex.ts:1\n\n\
         Stale: src/lex.ts\nStale: src/b.ts\nIndex: no revision write 2\nIndex: abc write 4\n"
    );
}
