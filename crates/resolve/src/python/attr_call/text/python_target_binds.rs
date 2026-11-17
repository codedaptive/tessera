//! Whether a Python assignment target binds a name itself.

/// Whether the assignment target `target` binds `name` itself (fork `pythonTargetBinds`,
/// name-matcher.ts:28177-28197): `name`, `*name`, or an element of a tuple or list target (`a, (name, b)`,
/// `[name, b]`). Each place `name` starts, not after a word character or `.` and ending at a word boundary (the
/// fork's `(?<![.\w])name\b`, `\w` ASCII), counts unless it is followed, after whitespace, by `.`, `[` or `(` (an
/// attribute, subscript or call of it), or sits inside a subscript: a `[` opened right after a word character, `)`
/// or `]`, not a list display. Rust's regex has no look-behind, so each start is checked by hand.
pub(crate) fn python_target_binds(target: &str, name: &str) -> bool {
    let is_word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let mut from = 0;
    while let Some(offset) = target.get(from..).and_then(|rest| rest.find(name)) {
        let at = from + offset;
        let end = at + name.len();
        from = at + name.chars().next().map_or(1, char::len_utf8);
        let before = target[..at].chars().next_back();
        let last = name.chars().next_back().or(before);
        let next = target[end..].chars().next();
        if name.is_empty()
            || before.is_some_and(|c| is_word(c) || c == '.')
            || last.is_some_and(is_word) == next.is_some_and(is_word)
        {
            continue;
        }
        from = end;
        if target[end..].trim_start().starts_with(['.', '[', '(']) {
            continue;
        }
        if !in_subscript(&target[..at]) {
            return true;
        }
    }
    false
}

/// Whether the text before a match leaves it inside a subscript bracket.
fn in_subscript(before: &str) -> bool {
    let mut stack: Vec<bool> = Vec::new();
    for (i, c) in before.char_indices() {
        match c {
            '[' => stack.push(before[..i].trim_end().ends_with(|p: char| p.is_ascii_alphanumeric() || p == '_' || p == ')' || p == ']')),
            '(' => stack.push(false),
            ']' | ')' => {
                stack.pop();
            }
            _ => {}
        }
    }
    stack.contains(&true)
}
