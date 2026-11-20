//! `group_rust_tokens`: flat tokens nested into bracket groups, the token trees macros are written in.

use super::{RustToken, TokenKind};

/// `tokens` with each `Open` and everything up to its `Close` folded into one `Group`. A stray `Close` is dropped
/// and a group left open holds the tokens to the end, so unbalanced source still yields a tree.
pub(crate) fn group_rust_tokens(tokens: Vec<RustToken>) -> Vec<RustToken> {
    let mut top = Vec::new();
    let mut open: Vec<RustToken> = Vec::new();
    for token in tokens {
        match token.kind {
            TokenKind::Open(delimiter) => open.push(RustToken {
                kind: TokenKind::Group(delimiter),
                ..token
            }),
            TokenKind::Close => {
                if let Some(mut group) = open.pop() {
                    group.end = token.end;
                    place(&mut open, &mut top, group);
                }
            }
            _ => place(&mut open, &mut top, token),
        }
    }
    while let Some(group) = open.pop() {
        place(&mut open, &mut top, group);
    }
    top
}

fn place(open: &mut [RustToken], top: &mut Vec<RustToken>, token: RustToken) {
    match open.last_mut() {
        Some(group) => group.children.push(token),
        None => top.push(token),
    }
}
