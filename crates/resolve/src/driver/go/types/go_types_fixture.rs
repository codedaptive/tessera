//! The Go project the `types` unit tests read: a module with `store`, `model` and `other` packages, a `main` package
//! that imports them, and a `store` file the index read nothing from.

use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, Node, NodeKind};

const MAIN: &str = "package main\n\nimport (\n\t\"context\"\n\t\"net/http\"\n\n\t\"example.com/p/model\"\n\t\"example.com/p/store\"\n\
\t\"example.com/p/internal/gone\"\n\text \"github.com/acme/kit/internal/x\"\n)\n";

const STORE: &str = "package store\n\nimport (\n\t\"context\"\n\t\"sync\"\n\n\t\"example.com/p/model\"\n)\n\n\
type Manager struct {\n\tBase // embedded\n\t*model.Item `json:\"item\"`\n\tsync.Mutex\n\tname string\n}\n\n\
type Base struct{ model.Item; count int }\n\n\
type Ptr = *Base\ntype Ctx = context.Context\ntype Dur int\ntype Items[T any] = List[T] /* list */\n\
type List[T any] struct{}\ntype Fn = func()\ntype Num = int\n";

const OTHER: &str = "package other\n\nimport \"example.com/p/store\"\n\ntype Manager struct{}\n\n\
type M = store.Manager\n\nfunc (m *Manager) Close() {}\nfunc (m *Manager) Flush() {}\n";

/// A Go node spanning `lines` (first and last), its name at `column` of the first line.
pub(super) fn go_node(id: &str, kind: NodeKind, qualified: &str, file: &str, lines: (u32, u32), column: u32) -> Node {
    let name = qualified.rsplit("::").next().unwrap_or(qualified);
    let mut n = node(id, kind, name, qualified, file, Language::Go, lines.0);
    n.end_line = lines.1;
    n.start_column = column;
    n
}

/// The project: every file but `store/huge.go` and `store/store_test.go` has its file node, so `store/huge.go` counts
/// as unread; a test file never does.
pub(super) fn go_project() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("go.mod", "module example.com/p\n");
    ctx.add_file("main.go", MAIN);
    ctx.add_file("store/store.go", STORE);
    ctx.add_file("store/huge.go", "package store\n\nfunc (m *Manager) String() string { return \"\" }\n");
    ctx.add_file("store/store_test.go", "package store\n\nfunc (m *Manager) Close() {}\n");
    ctx.add_file("model/item.go", "package model\n\ntype Item struct{}\n\nfunc (i *Item) Save() {}\n");
    ctx.add_file("other/other.go", OTHER);
    use NodeKind::{File, Method, Struct, TypeAlias};
    let s = "store/store.go";
    for n in [
        go_node("main_file", File, "main.go", "main.go", (1, 11), 0),
        go_node("store_file", File, "store.go", s, (1, 26), 0),
        go_node("model_file", File, "item.go", "model/item.go", (1, 5), 0),
        go_node("other_file", File, "other.go", "other/other.go", (1, 10), 0),
        go_node("manager", Struct, "Manager", s, (10, 15), 5),
        go_node("base", Struct, "Base", s, (17, 17), 5),
        go_node("ptr", TypeAlias, "Ptr", s, (19, 19), 5),
        go_node("ctx", TypeAlias, "Ctx", s, (20, 20), 5),
        go_node("dur", TypeAlias, "Dur", s, (21, 21), 5),
        go_node("items", TypeAlias, "Items", s, (22, 22), 5),
        go_node("list", Struct, "List", s, (23, 23), 5),
        go_node("fn", TypeAlias, "Fn", s, (24, 24), 5),
        go_node("num", TypeAlias, "Num", s, (25, 25), 5),
        go_node("store_flush", Method, "Manager::Flush", s, (30, 30), 0),
        go_node("base_reset", Method, "Base::Reset", s, (31, 31), 0),
        go_node("base_string", Method, "Base::String", s, (32, 32), 0),
        go_node("item", Struct, "Item", "model/item.go", (3, 3), 5),
        go_node("item_save", Method, "Item::Save", "model/item.go", (5, 5), 0),
        go_node("other_manager", Struct, "Manager", "other/other.go", (5, 5), 5),
        go_node("other_m", TypeAlias, "M", "other/other.go", (7, 7), 5),
        go_node("other_close", Method, "Manager::Close", "other/other.go", (9, 9), 0),
        go_node("other_flush", Method, "Manager::Flush", "other/other.go", (10, 10), 0),
    ] {
        ctx.add_node(n);
    }
    ctx
}
