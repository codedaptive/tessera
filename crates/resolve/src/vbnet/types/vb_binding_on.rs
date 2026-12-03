//! `vb_binding_on`: what one VB.NET line of code says a name is.

use std::sync::LazyLock;

use regex::{Captures, Regex};

use super::vb_binding_patterns::vb_binding_patterns;
use super::vb_patterns::VbPatterns;
use super::{read_vb_type, vb_value_binding, VbBinding, VbType};

/// What every binding of a name has on its line: a declaring keyword, or a type character. Most lines naming a
/// variable just use it (fork `VB_MAY_BIND`, vbnet-receivers.ts:264).
static VB_MAY_BIND: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(?:As|Dim|Static|Const|For|Each|Function|Sub|Catch|Using|From|Let|Aggregate)\b|[A-Za-z0-9_][$%&!#@]").ok()
});
/// A declaration keyword right before a name: the name is a member being declared, not a variable (fork
/// `VB_MEMBER_HEAD`, vbnet-receivers.ts:97-98).
static VB_MEMBER_HEAD: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(?:Function|Sub|Property|Event|Operator|Declare|Delegate|Class|Structure|Module|Interface|Enum|Namespace)\s+$").ok()
});
/// `.OfType(Of` or `.Cast(Of` in a `For Each` collection.
static ELEMENTS: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?i)\.\s*(?:OfType|Cast)\s*\(\s*Of\s+").ok());
/// What may follow the `Of` type to the end: its `)`, then an empty call's `()`.
static ELEMENTS_TAIL: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^[^()]*\)\s*(?:\(\s*\))?\s*$").ok());
/// A plain identifier: a `For Each` over a variable.
static IDENTIFIER: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^[A-Za-z_][A-Za-z0-9_]*$").ok());

/// What one line of code says `name` is, matched without regard to case: its `As` type (`Dim x As T`, `ByVal x As
/// T`, `x() As T`, `x As New T`), the type of the declarator after it (`Dim x, y As T`), its type character
/// (`Dim name$`), what its initializer is (`Dim x = New T(…)`), a `For Each` element type, or `Unknown` for a binding
/// that names no type. `None` when the line only uses the name (`x.Run()`), or declares it as a member (`Function
/// x() As T`) (fork `bindingOn`, vbnet-receivers.ts:260-302).
pub(crate) fn vb_binding_on(code: &str, name: &str) -> Option<VbBinding> {
    if !VB_MAY_BIND.as_ref()?.is_match(code) {
        return None;
    }
    let p = vb_binding_patterns(name)?;
    let declared = |c: &Captures| c.get(0).is_some_and(|m| !after_word_or_dot(code, m.start()) && !used(&code[m.end()..]));
    first_match(code, &p.name, declared)?;
    if let Some(binding) = as_clause(code, &p) {
        return Some(binding);
    }
    if let Some(m) = p.listed.find(code) {
        return Some(read_vb_type(code, m.end()).map_or(VbBinding::Unknown, VbBinding::Type));
    }
    if let Some(t) = type_char(code, &p) {
        return Some(VbBinding::Type(t));
    }
    // An assignment (`x = New Channel`) says nothing: the declared type is what the call binds to.
    let not_equality = |c: &Captures| c.get(0).is_some_and(|m| !code[m.end()..].starts_with('='));
    if let Some(c) = first_match(code, &p.inferred, not_equality) {
        return Some(vb_value_binding(&code[c.get(0)?.end()..]));
    }
    if let Some(c) = p.for_each.captures(code) {
        return Some(each_binding(c.get(1)?.as_str().trim()));
    }
    p.loose.is_match(code).then_some(VbBinding::Unknown)
}

/// The first `as_clause` match not right after a word character or `.` and not after a member's declaration
/// keyword, read as the type it names; `Unknown` when no type reads after it.
fn as_clause(code: &str, p: &VbPatterns) -> Option<VbBinding> {
    let head = VB_MEMBER_HEAD.as_ref()?;
    let mut at = 0;
    while let Some(c) = p.as_clause.captures_at(code, at) {
        let m = c.get(0)?;
        if after_word_or_dot(code, m.start()) {
            at = next_char(code, m.start());
            continue;
        }
        at = m.end();
        if head.is_match(&code[..m.start()]) {
            continue;
        }
        let Some(t) = read_vb_type(code, m.end()) else {
            return Some(VbBinding::Unknown);
        };
        // `As New T(…)`: the parentheses are the constructor's.
        let array = c.get(2).is_none() && (t.array || c.get(1).is_some());
        return Some(VbBinding::Type(VbType { array, ..t }));
    }
    None
}

/// The type a type character declares (`Dim aStr$`, `For i% = 0 …`), an array when bounds follow it, at the first
/// match not followed by more of a name (fork `VB_TYPE_CHARS`, vbnet-receivers.ts:80-83).
fn type_char(code: &str, p: &VbPatterns) -> Option<VbType> {
    let mut at = 0;
    while let Some(c) = p.type_char.captures_at(code, at) {
        let rest = &code[c.get(0)?.end()..];
        let array = match after_bounds(rest) {
            Some(after) if !name_goes_on(after) => Some(true),
            _ => (!name_goes_on(rest)).then_some(false),
        };
        if let Some(array) = array {
            let name = match c.get(1)?.as_str() {
                "$" => "String",
                "%" => "Integer",
                "&" => "Long",
                "!" => "Single",
                "#" => "Double",
                _ => "Decimal",
            };
            return Some(VbType { name: name.to_string(), array, ..VbType::default() });
        }
        at = next_char(code, c.get(0)?.start());
    }
    None
}

/// What a `For Each` over `collection` binds: the `Of` type of a closing `.OfType(Of T)` or `.Cast(Of T)`, else
/// the elements of a plain variable, else `Unknown`.
fn each_binding(collection: &str) -> VbBinding {
    let of_type = ELEMENTS.as_ref().zip(ELEMENTS_TAIL.as_ref()).and_then(|(elements, tail)| {
        let m = elements.find(collection)?;
        tail.is_match(&collection[m.end()..]).then(|| read_vb_type(collection, m.end()))?
    });
    match of_type {
        Some(t) => VbBinding::Type(t),
        None if IDENTIFIER.as_ref().is_some_and(|re| re.is_match(collection)) => {
            VbBinding::Each { collection: collection.to_string() }
        }
        None => VbBinding::Unknown,
    }
}

/// The first match of `re` that `accept` takes, trying each start in turn as a backtracking engine would.
fn first_match<'a>(code: &'a str, re: &Regex, accept: impl Fn(&Captures<'a>) -> bool) -> Option<Captures<'a>> {
    let mut at = 0;
    while let Some(c) = re.captures_at(code, at) {
        if accept(&c) {
            return Some(c);
        }
        at = next_char(code, c.get(0)?.start());
    }
    None
}

/// The byte index after the character at `at`, past the end when there is none.
fn next_char(code: &str, at: usize) -> usize {
    at + code[at..].chars().next().map_or(1, char::len_utf8)
}

/// Whether the character before byte `at` is an ASCII word character or `.` (the fork's `(?<![\w.])`).
fn after_word_or_dot(code: &str, at: usize) -> bool {
    code[..at].chars().next_back().is_some_and(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '.')
}

/// Whether what follows a name only uses it: more of a name, a `.Member`, or `(args)` that are not array bounds
/// (the fork's `declared` lookahead, vbnet-receivers.ts:239).
fn used(rest: &str) -> bool {
    if rest.starts_with(|ch: char| ch.is_ascii_alphanumeric() || ch == '_' || ch == '.') {
        return true;
    }
    let t = rest.trim_start();
    t.starts_with('.') || (t.starts_with('(') && after_bounds(t).is_none())
}

/// The text after array bounds (`()`, `(3)`, `(,)`) at the start of `rest`, whitespace before them allowed.
fn after_bounds(rest: &str) -> Option<&str> {
    rest.trim_start()
        .strip_prefix('(')?
        .trim_start_matches(|ch: char| ch.is_whitespace() || ch.is_ascii_digit() || ch == ',')
        .strip_prefix(')')
}

/// Whether more of a name, or another type character, follows (the fork's `(?![\w$%&!#@])`).
fn name_goes_on(rest: &str) -> bool {
    rest.starts_with(|ch: char| ch.is_ascii_alphanumeric() || "_$%&!#@".contains(ch))
}
