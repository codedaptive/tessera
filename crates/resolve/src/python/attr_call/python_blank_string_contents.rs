//! A Python line with the contents of its string literals blanked.

/// `line` with the contents of its string literals blanked, quotes kept, so a string never reads as code:
/// `log("a: return b")` holds no `return` (fork `pythonBlankStrings`, name-matcher.ts:28074-28086). A backslash in a
/// string skips the next character; a quote left open blanks the rest of the line (a triple-quoted string
/// continuing below). This is not `module_scope::blank_python_strings`, a different fork function.
pub(crate) fn python_blank_string_contents(line: &str) -> String {
    let chars: Vec<char> = line.chars().collect();
    let mut out = chars.clone();
    let n = chars.len();
    let mut i = 0;
    while i < n {
        let c = chars[i];
        if c != '"' && c != '\'' {
            i += 1;
            continue;
        }
        let q = if chars.get(i..i + 3) == Some(&[c, c, c][..]) { 3 } else { 1 };
        let mut j = i + q;
        while j < n && chars.get(j..j + q).is_none_or(|s| s.iter().any(|&x| x != c)) {
            j += if chars[j] == '\\' { 2 } else { 1 };
        }
        for slot in out.iter_mut().take(j.min(n)).skip(i + q) {
            *slot = ' ';
        }
        i = (j + q).min(n);
    }
    out.into_iter().collect()
}
