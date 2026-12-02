//! `class_strategy_method`: the method a call through a class reaches on it.

use super::inherited_class_method::inherited_class_method;
use crate::name_match::php::php_ancestor_method;
use ::resolve_base::context::ResolutionContext;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

/// The class's own method `method_name` in its file, by qualified name (`Outer::Store::save`, else `Store::save`
/// alone or at the end), or else the nearest one a declared supertype has (`inherited_class_method`), as a call on an
/// instance of the class finds it (fork `classStrategyMethod` with `findOwnMethod`, name-matcher.ts:31104-31110); for
/// a PHP class the one its traits and ancestors reach (`php_ancestor_method`). The fork's Ruby class/instance method
/// preference comes with Ruby.
pub(crate) fn class_strategy_method(
    class: &Node,
    method_name: &str,
    ctx: &dyn ResolutionContext,
) -> Option<Node> {
    let methods: Vec<Node> = ctx
        .get_nodes_in_file(&class.file_path)
        .into_iter()
        .filter(|n| n.kind == NodeKind::Method && n.name == method_name)
        .collect();
    let exact = format!("{}::{method_name}", class.qualified_name);
    let by_name = format!("{}::{method_name}", class.name);
    let tail = format!("::{by_name}");
    let own = methods
        .iter()
        .find(|n| n.qualified_name == exact)
        .or_else(|| {
            methods
                .iter()
                .find(|n| n.qualified_name == by_name || n.qualified_name.ends_with(&tail))
        });
    own.cloned().or_else(|| match class.language {
        Language::Php => php_ancestor_method(class, method_name, ctx),
        _ => inherited_class_method(std::slice::from_ref(class), method_name, ctx),
    })
}
