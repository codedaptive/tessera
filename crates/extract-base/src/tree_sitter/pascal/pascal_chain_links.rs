//! The links of a Pascal chain of names and calls (the fork's pascalChainLinks, tree-sitter.ts:9698-9721).

use super::super::ExtractorContext;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// The chain's names, head first, the calls' arguments and dereferences left out
    /// (`Logger.TLog.Create().Write` is `[Logger, TLog, Create, Write]`, `GetPanel(1).Series` is `[GetPanel, Series]`,
    /// `a^.Copy` is `[a, Copy]`, as Delphi dereferences a pointer for a member anyway). `None` when a link is anything
    /// else (an index, a cast in parentheses, a generic type).
    pub(crate) fn pascal_chain_links(&self, node: Node) -> Option<Vec<String>> {
        let mut links = Vec::new();
        let mut n = node;
        loop {
            match n.kind() {
                "exprDot" => {
                    let last = n.named_child(n.named_child_count().checked_sub(1)?);
                    let last = last.filter(|l| l.kind() == "identifier")?;
                    links.push(self.walk_source().node_text(last).to_string());
                }
                "exprCall" => {}
                "exprUnary" if is_dereference(n) => {}
                _ => break,
            }
            n = n.named_child(0)?;
        }
        if n.kind() != "identifier" {
            return None;
        }
        links.push(self.walk_source().node_text(n).to_string());
        links.reverse();
        Some(links)
    }
}

/// `a^`: an `exprUnary` whose last named child is the `^`.
fn is_dereference(unary: Node) -> bool {
    unary
        .named_child_count()
        .checked_sub(1)
        .and_then(|last| unary.named_child(last))
        .is_some_and(|last| last.kind() == "kHat")
}
