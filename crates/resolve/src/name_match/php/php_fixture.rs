//! Fixtures for the PHP type model's tests: a PHP node with its lines, and a project of files and nodes.

use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, Node, NodeKind};

/// A PHP node, its id its qualified name, spanning `start..=end`.
pub(super) fn php(kind: NodeKind, qn: &str, file: &str, start: u32, end: u32) -> Node {
    let name = qn.rsplit("::").next().unwrap_or(qn).rsplit('\\').next().unwrap_or(qn);
    let mut n = node(qn, kind, name, qn, file, Language::Php, start);
    n.end_line = end;
    n
}

/// A context holding `files` (indexed and on disk) and `nodes`.
pub(super) fn project(files: &[(&str, &str)], nodes: Vec<Node>) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    for (path, text) in files {
        ctx.add_file(path, text);
    }
    for n in nodes {
        ctx.add_node(n);
    }
    ctx
}

/// Laravel's `Pivot` (trait `AsPivot`, then `Model`, then `Base`), and `A`/`B`, which extend each other.
pub(super) fn eloquent() -> MemoryContext {
    let ns = "<?php\nnamespace Eloquent;\n";
    project(
        &[
            ("pivot.php", &format!("{ns}class Pivot extends Model {{\n    use AsPivot;\n    function own() {{}}\n}}\n")),
            ("as_pivot.php", &format!("{ns}trait AsPivot {{\n    function getForeignKey() {{}}\n}}\n")),
            ("model.php", &format!("{ns}class Model extends Base {{\n    function getForeignKey() {{}}\n    function save() {{}}\n}}\n")),
            ("base.php", &format!("{ns}class Base {{\n    function boot() {{}}\n}}\n")),
            ("a.php", "<?php\nclass A extends B {\n}\n"),
            ("b.php", "<?php\nclass B extends A {\n}\n"),
        ],
        vec![
            php(NodeKind::Class, "Eloquent::Pivot", "pivot.php", 3, 6),
            php(NodeKind::Method, "Eloquent::Pivot::own", "pivot.php", 5, 5),
            php(NodeKind::Trait, "Eloquent::AsPivot", "as_pivot.php", 3, 5),
            php(NodeKind::Method, "Eloquent::AsPivot::getForeignKey", "as_pivot.php", 4, 4),
            php(NodeKind::Class, "Eloquent::Model", "model.php", 3, 6),
            php(NodeKind::Method, "Eloquent::Model::getForeignKey", "model.php", 4, 4),
            php(NodeKind::Method, "Eloquent::Model::save", "model.php", 5, 5),
            php(NodeKind::Class, "Eloquent::Base", "base.php", 3, 5),
            php(NodeKind::Method, "Eloquent::Base::boot", "base.php", 4, 4),
            php(NodeKind::Class, "A", "a.php", 2, 3),
            php(NodeKind::Class, "B", "b.php", 2, 3),
        ],
    )
}

/// The node of `ctx` qualified `qn`, which a test declared.
pub(super) fn decl(ctx: &MemoryContext, qn: &str) -> Node {
    use ::resolve_base::context::ResolutionContext;
    ctx.get_nodes_by_qualified_name(qn).remove(0)
}
