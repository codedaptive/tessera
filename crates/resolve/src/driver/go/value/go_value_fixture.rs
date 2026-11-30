//! The Go project the `value` unit tests read: a module whose `main` package calls into its `chi` package and the
//! standard library.

use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, Node, NodeKind};

/// `main.go`; each local's line is the one the tests name.
const MAIN: &str = "package main\n\nimport (\n\t\"errors\"\n\t\"net/http\"\n\n\t\"example.com/p/chi\"\n)\n\n\
type T struct {\n\tName string\n\tKids []*T\n}\n\nvar root *T\n\n\
func f() (*T, error) { return nil, nil }\n\nfunc newClient() (int, *chi.Mux) { return 0, nil }\n\n\
func run(w http.ResponseWriter, xs []T) {\n\
\tc, err := f()\n\
\t_, cli := newClient()\n\
\tr := chi.NewRouter()\n\
\tx := chi.Route{}\n\
\th := r.Group().Group()\n\
\tfl := w.(http.Flusher)\n\
\te := errors.New(\"a\")\n\
\tp := &T{}\n\
\tk := xs[0].Kids\n\
\troute := r.Routes[0]\n\
\thr, herr := r.Handler()\n\
\tq := root\n\
\tfor _, v := range xs {\n\t\t_ = v\n\t}\n\
\ta, b := w.(http.Flusher), 1\n\
\t_ = c\n}\n\n\
func Keep[V any](v V) {\n\tkept := v\n\t_ = kept\n}\n";

const CHI: &str = "package chi\n\ntype Mux struct {\n\tRoutes  []Route\n\tHandler func() (*Route, error)\n}\n\n\
type Route struct{ Pattern string }\n\nfunc NewRouter() *Mux { return nil }\n\n\
func (m *Mux) Group() *Mux { return m }\n";

/// A Go node spanning `lines` (first and last), its name at `column` of the first line, with `signature`.
fn go_node(
    id: &str,
    kind: NodeKind,
    qualified: &str,
    file: &str,
    lines: (u32, u32),
    column: u32,
    signature: &str,
) -> Node {
    let name = qualified.rsplit("::").next().unwrap_or(qualified);
    let mut n = node(id, kind, name, qualified, file, Language::Go, lines.0);
    n.end_line = lines.1;
    n.start_column = column;
    n.signature = (!signature.is_empty()).then(|| signature.to_string());
    n
}

/// The project, every file indexed.
pub(super) fn go_value_project() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("go.mod", "module example.com/p\n");
    ctx.add_file("main.go", MAIN);
    ctx.add_file("chi/mux.go", CHI);
    use NodeKind::{File, Function, Method, Struct, Variable};
    let (m, c) = ("main.go", "chi/mux.go");
    for n in [
        go_node("main_file", File, "main.go", m, (1, 44), 0, ""),
        go_node("t", Struct, "T", m, (10, 13), 5, ""),
        go_node("root", Variable, "root", m, (15, 15), 4, ""),
        go_node("f", Function, "f", m, (17, 17), 5, "() (*T, error)"),
        go_node("new_client", Function, "newClient", m, (19, 19), 5, "() (int, *chi.Mux)"),
        go_node("run", Function, "run", m, (21, 39), 5, "(w http.ResponseWriter, xs []T)"),
        go_node("keep", Function, "Keep", m, (41, 44), 5, "(v V)"),
        go_node("chi_file", File, "mux.go", c, (1, 12), 0, ""),
        go_node("mux", Struct, "Mux", c, (3, 6), 5, ""),
        go_node("route", Struct, "Route", c, (8, 8), 5, ""),
        go_node("new_router", Function, "NewRouter", c, (10, 10), 5, "() *Mux"),
        go_node("group", Method, "Mux::Group", c, (12, 12), 14, "() *Mux"),
    ] {
        ctx.add_node(n);
    }
    ctx
}
