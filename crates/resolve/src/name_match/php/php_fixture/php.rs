//! `php`: a PHP node fixture.

use ::resolve_base::test_support::node;
use ::shared::{Language, Node, NodeKind};

/// A PHP node, its id its qualified name, spanning `start..=end`.
pub(in crate::name_match::php) fn php(kind: NodeKind, qn: &str, file: &str, start: u32, end: u32) -> Node {
    let name = qn.rsplit("::").next().unwrap_or(qn).rsplit('\\').next().unwrap_or(qn);
    let mut n = node(qn, kind, name, qn, file, Language::Php, start);
    n.end_line = end;
    n
}
