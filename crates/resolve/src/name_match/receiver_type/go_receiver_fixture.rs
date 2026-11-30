//! The Go project the receiver unit tests read: a `main` package whose `run` declares receivers every way the Go
//! receiver step reads, and a `store` package it imports. `run` has no function node, so the declaration patterns
//! scan from line one and reach the package-level `var lg`.

use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::UnresolvedRef;
use ::shared::{Language, Node, NodeKind, ReferenceKind};

/// The line inside `run` every receiver is declared above.
pub(crate) const RUN_LINE: u32 = 33;

/// The line inside `shadow`, whose parameter `lg` hides the package-level `lg`.
pub(crate) const SHADOW_LINE: u32 = 37;

const MAIN: &str = "package main\n\nimport (\n\t\"context\"\n\t\"errors\"\n\t\"net/http\"\n\n\t\"example.com/p/store\"\n)\n\n\
var lg *store.Store\nvar errX = errors.New(\"x\")\nvar count int\n\ntype Role string\n\nconst RoleA Role = \"a\"\n\n\
func (r Role) String() string { return \"\" }\n\nfunc newStore() *store.Store { return nil }\n\n\
func run(w http.ResponseWriter, s *store.Store) {\n\
\ta := store.Open()\n\
\tb := &store.Store{}\n\
\tvar c store.Store\n\
\tctx, cancel := context.WithCancel(nil)\n\
\tf, ok := w.(http.Flusher)\n\
\tl, _ := w.(store.Saver)\n\
\tg := newStore()\n\
\tvar lit []int\n\
\tvar q Queue\n\
\t_, _, _, _, _, _, _, _, _, _, _ = a, b, c, ctx, cancel, f, ok, l, g, lit, q\n}\n\n\
func shadow(lg int) {\n\t_ = lg\n}\n";

const STORE: &str = "package store\n\ntype Store struct{}\n\ntype Saver interface {\n\tSave()\n}\n\n\
func Open() *Store { return nil }\n\nfunc (s *Store) Save() {}\n";

fn go_node(id: &str, kind: NodeKind, qualified: &str, file: &str, line: u32, signature: &str) -> Node {
    let name = qualified.rsplit("::").next().unwrap_or(qualified);
    let mut n = node(id, kind, name, qualified, file, Language::Go, line);
    n.signature = (!signature.is_empty()).then(|| signature.to_string());
    n
}

/// The project, every file indexed.
pub(crate) fn go_receiver_project() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("go.mod", "module example.com/p\n");
    ctx.add_file("main.go", MAIN);
    ctx.add_file("store/store.go", STORE);
    use NodeKind::{Constant, File, Function, Interface, Method, Struct, TypeAlias, Variable};
    let (m, s) = ("main.go", "store/store.go");
    for n in [
        go_node("main_file", File, "main.go", m, 1, ""),
        go_node("lg", Variable, "lg", m, 11, ""),
        go_node("err_x", Variable, "errX", m, 12, ""),
        go_node("count", Variable, "count", m, 13, ""),
        go_node("role", TypeAlias, "Role", m, 15, ""),
        go_node("role_a", Constant, "RoleA", m, 17, ""),
        go_node("role_string", Method, "Role::String", m, 19, "() string"),
        go_node("new_store", Function, "newStore", m, 21, "() *store.Store"),
        go_node("store_file", File, "store.go", s, 1, ""),
        go_node("store", Struct, "Store", s, 3, ""),
        go_node("saver", Interface, "Saver", s, 5, ""),
        go_node("saver_save", Method, "Saver::Save", s, 6, "()"),
        go_node("open", Function, "Open", s, 9, "() *Store"),
        go_node("store_save", Method, "Store::Save", s, 11, "()"),
    ] {
        ctx.add_node(n);
    }
    ctx
}

/// A reference named `name` of `kind` in `main.go` at `line`, column 1.
pub(crate) fn go_ref(name: &str, kind: ReferenceKind, line: u32) -> UnresolvedRef {
    let mut r = uref("caller", name, kind, "main.go", Language::Go, line);
    r.column = 1;
    r
}
