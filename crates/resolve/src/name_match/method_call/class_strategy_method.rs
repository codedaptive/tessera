//! `class_strategy_method`: the method a call through a class reaches on it.

use super::find_own_method::find_own_method;
use super::inherited_class_method::inherited_class_method;
use crate::name_match::php::php_ancestor_method;
use crate::name_match::ruby_scope::{ruby_ancestor_method, RubyMemo, RubyMethodKind};
use ::resolve_base::context::ResolutionContext;
use ::shared::Language;
use ::shared::Node;

/// The class's own method `method_name` in its file (`find_own_method`), or else the nearest one a declared supertype
/// has (`inherited_class_method`), as a call on an instance of the class finds it (fork `classStrategyMethod`,
/// name-matcher.ts:31104-31110); for a PHP class the one its traits and ancestors reach (`php_ancestor_method`); for a
/// Ruby class the one its ancestors reach (`ruby_ancestor_method`, through a `RubyMemo` of this call's own). `kind`
/// picks between a Ruby class's two methods of the name, `def self.m` and `def m`, which share one qualified name:
/// those of the kind are looked at first (`find_own_method`), and a `Class` kind's inherited method is a class method.
pub(crate) fn class_strategy_method(
    class: &Node,
    method_name: &str,
    ctx: &dyn ResolutionContext,
    kind: Option<RubyMethodKind>,
) -> Option<Node> {
    find_own_method(class, method_name, ctx, kind).or_else(|| match class.language {
        Language::Ruby => ruby_ancestor_method(&class.qualified_name, method_name, ctx, &RubyMemo::default(), kind),
        Language::Php => php_ancestor_method(class, method_name, ctx),
        _ => inherited_class_method(std::slice::from_ref(class), method_name, ctx),
    })
}
