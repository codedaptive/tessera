//! `bind_parameters`: bind each parameter list's names in its body, and each `for` head's in its loop.

use std::collections::HashSet;
use std::sync::OnceLock;

use regex::bytes::Regex;

use super::block_end::block_end;
use super::brackets::Brackets;
use super::dart_keywords::is_dart_keyword;
use super::enclosing_block::enclosing_block;
use super::end_of_constructor::end_of_constructor;
use super::end_of_statement::end_of_statement;
use super::for_head_names::for_head_names;
use super::is_call_arguments::is_call_arguments;
use super::is_constructor_head::is_constructor_head;
use super::parameter_names::parameter_names;
use super::skip_space::skip_space;
use super::token::Token;
use super::token_before::token_before;

/// Binds each parameter list a body follows in that body, and a `for` head's variables in its loop (fork
/// `bindParameters`, `dart-local-scope.ts:143-182`). A group a control-flow keyword heads (`if (create) {`) holds an
/// expression, and a call's arguments (`: super(x) {`, `: _f = make(x) {` in an initializer list) bind nothing. A
/// function declared in a block binds its own name there, to the block's end, as a local function. Returns the
/// offsets of the groups read as parameter lists.
pub(super) fn bind_parameters(
    code: &[u8],
    b: &Brackets,
    bind: &mut dyn FnMut(&[u8], usize, usize, bool),
) -> HashSet<usize> {
    let mut lists = HashSet::new();
    for k in 0..b.at.len() {
        let (close, Some(open)) = (b.at[k], b.partner[k]) else {
            continue;
        };
        if code[close] != b')' {
            continue;
        }
        let from = b.at[open];
        let head = token_before(code, from);
        let i = after_modifier(code, skip_space(code, close + 1));
        let list = &code[from + 1..close];
        let block = (code.get(i) == Some(&b'{') && b.at.get(k + 1) == Some(&i))
            .then(|| b.partner[k + 1])
            .flatten()
            .map(|end| b.at[end]);
        if let Token::Word(b"for", _) = head {
            let end = block.unwrap_or_else(|| end_of_statement(code, b, i, false));
            for name in for_head_names(list) {
                bind(name, from, end, false);
            }
            lists.insert(from);
            continue;
        }
        if matches!(head, Token::Word(b"if" | b"while" | b"switch", _)) {
            continue;
        }
        let Some((start, end)) = body_scope(code, b, head, i, block) else {
            continue;
        };
        if is_call_arguments(code, head) {
            continue;
        }
        lists.insert(from);
        for name in parameter_names(list) {
            bind(&name, start, end, false);
        }
        // `int make() => 2;` in a block: a local function, a node of its own.
        if let Token::Word(word, at) = head {
            if let Some(around) = enclosing_block(code, b, at).filter(|_| !is_dart_keyword(word)) {
                bind(word, at, block_end(code, b, around), true);
            }
        }
    }
    lists
}

/// Past an `async`, `async*` or `sync*` at `at`, read in the eight bytes there as the fork does (`:159-160`).
fn after_modifier(code: &[u8], at: usize) -> usize {
    static MODIFIER: OnceLock<Regex> = OnceLock::new();
    let modifier = MODIFIER.get_or_init(|| Regex::new(r"(?-u)^(?:async\s*\*?|sync\s*\*)").expect("valid regex"));
    let window = &code[at..code.len().min(at + 8)];
    modifier.find(window).map_or(at, |m| skip_space(code, at + m.end()))
}

/// The scope of a parameter list's names, whose list closes just before `at` (`:170-173`): the block that follows,
/// a `=> …` body to its end, or a constructor's initializer list and body.
fn body_scope(code: &[u8], b: &Brackets, head: Token<'_>, at: usize, block: Option<usize>) -> Option<(usize, usize)> {
    if let Some(end) = block {
        return Some((at, end));
    }
    if code[at..].starts_with(b"=>") {
        return Some((at, end_of_statement(code, b, at + 2, true)));
    }
    (code.get(at) == Some(&b':') && is_constructor_head(code, head)).then(|| (at, end_of_constructor(code, b, at + 1)))
}
