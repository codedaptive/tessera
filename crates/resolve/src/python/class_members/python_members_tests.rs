//! Python class member lookup and shadowing.

use super::python_members;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, Node, NodeKind};

fn py(id: &str, kind: NodeKind, name: &str, qualified: &str, start: u32, end: u32) -> Node {
    let mut n = node(id, kind, name, qualified, "a.py", Language::Python, start);
    n.end_line = end;
    n
}

fn ids(nodes: Vec<Node>) -> Vec<String> {
    nodes.into_iter().map(|n| n.id).collect()
}

// Fork name-matcher.ts:502-511: own members take precedence over base members.
#[test]
fn zut_own_member_wins_over_base() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "class Base:\n    def run(self): pass\nclass Child(Base):\n    def run(self): pass\n");
    let base = py("base", NodeKind::Class, "Base", "Base", 1, 2);
    let child = py("child", NodeKind::Class, "Child", "Child", 3, 4);
    for n in [base, child.clone(), py("base_run", NodeKind::Method, "run", "Base::run", 2, 2), py("child_run", NodeKind::Method, "run", "Child::run", 4, 4)] {
        ctx.add_node(n);
    }
    assert_eq!(ids(python_members(&child, "run", &ctx)), vec!["child_run"]);
}

// Fork name-matcher.ts:505-507: assignments and annotations shadow even an existing method.
#[test]
fn zut_assignment_and_annotation_shadow_method_with_class() {
    for assignment in ["self.x = 1", "x: int", "x = 1"] {
        let mut ctx = MemoryContext::default();
        ctx.add_file("a.py", &format!("class C:\n    def init(self):\n        {assignment}\n    def x(self): pass\n"));
        let class = py("class", NodeKind::Class, "C", "C", 1, 4);
        ctx.add_node(class.clone());
        ctx.add_node(py("method", NodeKind::Method, "x", "C::x", 4, 4));
        assert_eq!(ids(python_members(&class, "x", &ctx)), vec!["class"], "{assignment}");
    }
}

// Fork name-matcher.ts:508-510 searches bases only when no own member exists.
#[test]
fn zut_member_is_found_in_base() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "class Base:\n    def run(self): pass\nclass Child(Base):\n    pass\n");
    let child = py("child", NodeKind::Class, "Child", "Child", 3, 4);
    for n in [py("base", NodeKind::Class, "Base", "Base", 1, 2), child.clone(), py("run", NodeKind::Method, "run", "Base::run", 2, 2)] {
        ctx.add_node(n);
    }
    assert_eq!(ids(python_members(&child, "run", &ctx)), vec!["run"]);
}

// Fork name-matcher.ts:502-504 prevents cycles in inheritance.
#[test]
fn zut_base_cycle_terminates_without_a_member() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "class A(B):\n    pass\nclass B(A):\n    pass\n");
    let a = py("a", NodeKind::Class, "A", "A", 1, 2);
    ctx.add_node(a.clone());
    ctx.add_node(py("b", NodeKind::Class, "B", "B", 3, 4));
    assert!(python_members(&a, "missing", &ctx).is_empty());
}
