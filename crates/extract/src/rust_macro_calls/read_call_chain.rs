//! `read_call_chain`: every call in one expression chain, `Foo::new().add(p).build()?.len()`, named as the kernel
//! names each.

use super::{
    extend_receiver, macro_call_name, read_chain_root, read_macro_calls, skip_generic, token_is,
    CallReceiver, RustToken, TokenKind,
};

/// Reads the chain starting at `items[at]`: its head, then each `.field`, `.0`, `.method(..)`, `.method::<T>(..)`,
/// `[index]`, `?` and `.await` after it. Every call goes to `out` at the head's byte, since the kernel places each
/// call of a chain at the chain's start. Arguments and index groups are read too. Returns the index past the chain.
pub(crate) fn read_call_chain(
    source: &str,
    items: &[RustToken],
    at: usize,
    out: &mut Vec<(usize, String)>,
) -> usize {
    let head = items[at].start;
    let (mut receiver, mut next) = read_chain_root(source, items, at, out);
    loop {
        let token = items.get(next);
        if let Some(index) = token.filter(|token| token.kind == TokenKind::Group(b'[')) {
            read_macro_calls(source, &index.children, out);
            (receiver, next) = (CallReceiver::Other, next + 1);
            continue;
        }
        if token_is(source, token, "?") {
            (receiver, next) = (CallReceiver::Other, next + 1);
            continue;
        }
        let Some(link) = items.get(next + 1).filter(|_| token_is(source, token, ".")) else {
            return next;
        };
        let text = &source[link.start..link.end];
        match link.kind {
            TokenKind::Keyword if text == "await" => {
                (receiver, next) = (CallReceiver::Other, next + 2)
            }
            TokenKind::Literal => {
                (receiver, next) = (extend_receiver(receiver, text, false), next + 2)
            }
            TokenKind::Ident => {
                let mut arguments = next + 2;
                if token_is(source, items.get(arguments), "::")
                    && token_is(source, items.get(arguments + 1), "<")
                {
                    arguments = skip_generic(source, items, arguments + 1);
                }
                let Some(group) = items
                    .get(arguments)
                    .filter(|token| token.kind == TokenKind::Group(b'('))
                else {
                    (receiver, next) = (extend_receiver(receiver, text, false), arguments);
                    continue;
                };
                if let Some(name) = macro_call_name(&receiver, text) {
                    out.push((head, name));
                }
                read_macro_calls(source, &group.children, out);
                (receiver, next) = (extend_receiver(receiver, text, true), arguments + 1);
            }
            _ => return next,
        }
    }
}
