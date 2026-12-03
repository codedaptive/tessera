//! A small Ruby project for the scope tests: `Shop::Widget < Shop::Base` with prepended, included and extended
//! modules, written out in `lib/base.rb` and `lib/finder.rb`.

use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, Node, NodeKind};

pub(crate) const BASE_RB: &str = "\
module Shop
  module Helpers
    def helper; end
  end
  module Loud
    def shout; end
  end
  module Tracked
    def self.track; end
  end
  class Base
    include Helpers
    include Loud
    def self.build; end
  end
  class Widget < Base
    prepend Tracked
    include Loud, ::Kernelish
    extend Finder
    def run
      helper
    end
    def self.go; end
    def build; end
  end
end
";

pub(crate) const FINDER_RB: &str = "module Finder\n  def find; end\nend\n";

/// A Ruby node `id` of `kind` named by the last segment of `qn`, spanning `lines`, static when `is_static`.
pub(crate) fn ruby_node(id: &str, kind: NodeKind, qn: &str, file: &str, lines: (u32, u32), is_static: bool) -> Node {
    let name = qn.rsplit("::").next().unwrap_or(qn);
    let mut n = node(id, kind, name, qn, file, Language::Ruby, lines.0);
    n.end_line = lines.1;
    n.is_static = is_static.then_some(true);
    n
}

/// The project: `BASE_RB`'s classes, modules and methods, `FINDER_RB`'s `Finder::find`, and a
/// `Shop::Loud::ClassMethods::make` a class including `Loud` answers as a class method.
pub(crate) fn ruby_project() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file("lib/base.rb", BASE_RB);
    ctx.add_file("lib/finder.rb", FINDER_RB);
    let b = "lib/base.rb";
    for n in [
        ruby_node("shop", NodeKind::Module, "Shop", b, (1, 26), false),
        ruby_node("helpers", NodeKind::Module, "Shop::Helpers", b, (2, 4), false),
        ruby_node("helpers-helper", NodeKind::Method, "Shop::Helpers::helper", b, (3, 3), false),
        ruby_node("loud", NodeKind::Module, "Shop::Loud", b, (5, 7), false),
        ruby_node("loud-shout", NodeKind::Method, "Shop::Loud::shout", b, (6, 6), false),
        ruby_node("loud-make", NodeKind::Method, "Shop::Loud::ClassMethods::make", b, (6, 6), false),
        ruby_node("tracked", NodeKind::Module, "Shop::Tracked", b, (8, 10), false),
        ruby_node("tracked-track", NodeKind::Method, "Shop::Tracked::track", b, (9, 9), true),
        ruby_node("base", NodeKind::Class, "Shop::Base", b, (11, 15), false),
        ruby_node("base-build", NodeKind::Method, "Shop::Base::build", b, (14, 14), true),
        ruby_node("widget", NodeKind::Class, "Shop::Widget", b, (16, 25), false),
        ruby_node("widget-run", NodeKind::Method, "Shop::Widget::run", b, (20, 22), false),
        ruby_node("widget-go", NodeKind::Method, "Shop::Widget::go", b, (23, 23), true),
        ruby_node("widget-build", NodeKind::Method, "Shop::Widget::build", b, (24, 24), false),
        ruby_node("finder", NodeKind::Module, "Finder", "lib/finder.rb", (1, 3), false),
        ruby_node("finder-find", NodeKind::Method, "Finder::find", "lib/finder.rb", (2, 2), false),
    ] {
        ctx.add_node(n);
    }
    ctx
}
