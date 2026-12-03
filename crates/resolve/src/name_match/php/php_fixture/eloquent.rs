//! `eloquent`: Laravel's Eloquent hierarchy as a project fixture.

use super::php::php;
use super::project::project;
use ::resolve_base::context::MemoryContext;
use ::shared::NodeKind;

/// Laravel's `Pivot` (trait `AsPivot`, then `Model`, then `Base`), and `A`/`B`, which extend each other.
pub(in crate::name_match::php) fn eloquent() -> MemoryContext {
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
