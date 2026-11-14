//! `read_dart_directives`: the directives at the head of a Dart source file.

use super::add_directive::add_directive;
use super::dart_directives::DartDirectives;
use super::identifier_at::identifier_at;
use super::read_directive_tokens::read_directive_tokens;
use super::skip_annotation::skip_annotation;
use super::skip_trivia::skip_trivia;

/// The keywords a directive starts with (fork `DIRECTIVE_KEYWORDS`, `dart-libraries.ts:78`).
const DIRECTIVE_KEYWORDS: [&str; 4] = ["library", "import", "export", "part"];

/// The `library`, `part`, `part of`, `import` and `export` directives at the head of a Dart source file, past its
/// byte-order mark, its `#!` script tag, comments and metadata, up to the first thing that is no directive (fork
/// `readDartDirectives`, `dart-libraries.ts:316-338`).
pub(crate) fn read_dart_directives(source: &str) -> DartDirectives {
    let mut out = DartDirectives::default();
    let mut i = if source.starts_with('\u{feff}') { '\u{feff}'.len_utf8() } else { 0 };
    if source[i..].starts_with("#!") {
        i = source[i..].find('\n').map_or(source.len(), |newline| i + newline + 1);
    }
    loop {
        i = skip_trivia(source, i);
        if i >= source.len() {
            break;
        }
        if source.as_bytes()[i] == b'@' {
            i = skip_annotation(source, i);
            continue;
        }
        let Some(keyword) = identifier_at(source, i).filter(|word| DIRECTIVE_KEYWORDS.contains(word)) else {
            break;
        };
        let Some((tokens, end)) = read_directive_tokens(source, i + keyword.len()) else {
            break;
        };
        if !add_directive(&mut out, keyword, &tokens) {
            break;
        }
        i = end;
    }
    out
}
