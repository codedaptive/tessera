use ::resolve_base::test_support::node;
use ::shared::{Language, Node, NodeKind};

pub(super) fn route(id: &str) -> Node {
    node(id, NodeKind::Route, id, id, "src/routes/+page.svelte", Language::Svelte, 1)
}
