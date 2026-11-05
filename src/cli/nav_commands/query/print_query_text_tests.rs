use super::print_query_text;
use crate::cli::{Glyphs, ANSI_COLORS, ASCII_GLYPHS, UNICODE_GLYPHS};

#[test]
fn color_query_result_paints_each_fork_span() {
    let g = Glyphs { colors: ANSI_COLORS, ..UNICODE_GLYPHS };
    let mut out = Vec::new();
    print_query_text("p", &[hit("parse", "function", "a.ts", 3, Some("(s)"))], true, 1.0, &g, &mut out).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), "\x1b[1m\nSearch Results for \"p\":\n\x1b[0m\n\x1b[36mfunction    \x1b[0m\x1b[37mparse\x1b[0m\n\x1b[2m  a.ts:3\x1b[0m\n\x1b[2m  (s)\x1b[0m\n\n\x1b[2mResults truncated at 1; pass --limit to widen.\x1b[0m\n");
}

#[test]
fn color_query_miss_paints_only_info_glyph() {
    let g = Glyphs { colors: ANSI_COLORS, ..UNICODE_GLYPHS };
    let mut out = Vec::new();
    print_query_text("nothing", &[], false, 10.0, &g, &mut out).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), format!("\x1b[34m{}\x1b[0m No results found for \"nothing\"\n", g.info));
}
use crate::tools::search::rank::SearchResult;
use serde_json::json;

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

fn print(search: &str, results: &[SearchResult], truncated: bool, limit: f64) -> String {
    let mut out = Vec::new();
    print_query_text(search, results, truncated, limit, &UNICODE_GLYPHS, &mut out).unwrap();
    String::from_utf8(out).unwrap()
}

#[test]
fn each_result_is_kind_name_location_and_signature_when_present() {
    let results = [
        hit("parseToken", "function", "src/lex.ts", 12, Some("(text: string): Token")),
        hit("Lexer", "class", "src/lex.ts", 3, None),
    ];
    assert_eq!(
        print("parse", &results, false, 10.0),
        "\nSearch Results for \"parse\":\n\n\
         function    parseToken\n  src/lex.ts:12\n  (text: string): Token\n\n\
         class       Lexer\n  src/lex.ts:3\n\n"
    );
}

#[test]
fn the_location_always_carries_the_line_and_every_kind_is_padded_to_twelve() {
    let results = [hit("File", "file", "a.ts", 0, None), hit("Member", "enum_member", "a.ts", 2, None)];
    assert_eq!(
        print("x", &results, false, 10.0),
        "\nSearch Results for \"x\":\n\nfile        File\n  a.ts:0\n\nenum_member Member\n  a.ts:2\n\n"
    );
}

#[test]
fn a_cut_ends_the_list_with_the_truncation_line() {
    assert_eq!(
        print("p", &[hit("p", "function", "a.ts", 1, None)], true, 1.0),
        "\nSearch Results for \"p\":\n\nfunction    p\n  a.ts:1\n\nResults truncated at 1; pass --limit to widen.\n"
    );
}

#[test]
fn no_results_is_one_info_line_even_when_cut() {
    assert_eq!(print("nothing", &[], false, 10.0), format!("{} No results found for \"nothing\"\n", UNICODE_GLYPHS.info));
    // `query -l 0` cuts every hit: the fork still only says there are none.
    assert_eq!(print("q", &[], true, 0.0), format!("{} No results found for \"q\"\n", UNICODE_GLYPHS.info));
    let mut out = Vec::new();
    print_query_text("q", &[], false, 10.0, &ASCII_GLYPHS, &mut out).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), format!("{} No results found for \"q\"\n", ASCII_GLYPHS.info));
}
