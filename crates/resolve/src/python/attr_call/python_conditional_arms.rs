//! The two arms of a top-level Python conditional expression.

/// The arms of a top-level `A if c else B`, each trimmed, or `None` when `raw` is not one (fork
/// `pythonConditionalArms`, name-matcher.ts:27974-27994). `if` and `else` count only at bracket depth 0, after a
/// whitespace character and followed by one; string literals are skipped (a backslash in one skips the next
/// character), so a keyword inside brackets or a string does not count.
pub(crate) fn python_conditional_arms(raw: &str) -> Option<(String, String)> {
    let chars: Vec<char> = raw.chars().collect();
    let at = |i: usize, word: &str| {
        let w: Vec<char> = word.chars().collect();
        chars.get(i..i + w.len()) == Some(&w[..]) && chars.get(i + w.len()).is_some_and(|c| c.is_whitespace())
    };
    let text = |from: usize, to: usize| chars[from..to].iter().collect::<String>().trim().to_string();
    let mut depth: i32 = 0;
    let mut if_at: Option<usize> = None;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '"' || c == '\'' {
            let close = if chars.get(i..i + 3) == Some(&[c, c, c][..]) { 3 } else { 1 };
            let mut j = i + close;
            while j < chars.len() && chars.get(j..j + close) != Some(&vec![c; close][..]) {
                j += if chars[j] == '\\' { 2 } else { 1 };
            }
            i = j + close;
            continue;
        }
        if matches!(c, '(' | '[' | '{') {
            depth += 1;
        } else if matches!(c, ')' | ']' | '}') {
            depth -= 1;
        } else if depth == 0 && i > 0 && chars[i - 1].is_whitespace() {
            match if_at {
                None if at(i, "if") => if_at = Some(i),
                Some(start) if at(i, "else") => return Some((text(0, start), text(i + 4, chars.len()))),
                _ => {}
            }
        }
        i += 1;
    }
    None
}
