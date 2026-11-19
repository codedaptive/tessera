use super::superclasses_of::superclasses_of;
use ::resolve_base::{context::MemoryContext, test_support::node};
use ::shared::{Language, Node, NodeKind};

const TYPED: &str = "class Base {}\nclass Peer {}\ninterface Shape {}\nclass Child extends Base implements Peer, Shape {\n}\n";

fn class(ctx: &mut MemoryContext, name: &str, kind: NodeKind, file: &str, language: Language, line: u32) -> Node {
    let mut n = node(name, kind, name, name, file, language, line);
    n.end_line = line + 1;
    ctx.add_node(n.clone());
    n
}

fn names(nodes: Vec<Node>) -> Vec<String> {
    nodes.into_iter().map(|n| n.id).collect()
}

#[test]
fn zut_implemented_class_is_not_a_superclass() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("t.ts", TYPED);
    class(&mut ctx, "Base", NodeKind::Class, "t.ts", Language::Typescript, 1);
    class(&mut ctx, "Peer", NodeKind::Class, "t.ts", Language::Typescript, 2);
    let child = class(&mut ctx, "Child", NodeKind::Class, "t.ts", Language::Typescript, 4);
    ctx.record_supertype("Child", "Peer");
    ctx.record_supertype("Child", "Base");
    assert_eq!(names(superclasses_of(&child, &ctx)), vec!["Base".to_string()]);
}

#[test]
fn zut_unreadable_header_keeps_every_class() {
    let mut ctx = MemoryContext::default();
    class(&mut ctx, "Base", NodeKind::Class, "gone.ts", Language::Typescript, 1);
    class(&mut ctx, "Peer", NodeKind::Class, "gone.ts", Language::Typescript, 2);
    class(&mut ctx, "Shape", NodeKind::Interface, "gone.ts", Language::Typescript, 3);
    let child = class(&mut ctx, "Child", NodeKind::Class, "gone.ts", Language::Typescript, 4);
    for parent in ["Base", "Shape", "Peer"] {
        ctx.record_supertype("Child", parent);
    }
    assert_eq!(names(superclasses_of(&child, &ctx)), vec!["Base".to_string(), "Peer".to_string()]);
}

#[test]
fn zut_class_of_another_language_is_not_a_superclass() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.js", "class Child extends Base {\n}\n");
    class(&mut ctx, "Base", NodeKind::Class, "base.py", Language::Python, 1);
    let child = class(&mut ctx, "Child", NodeKind::Class, "a.js", Language::Javascript, 1);
    ctx.record_supertype("Child", "Base");
    assert!(superclasses_of(&child, &ctx).is_empty());
}
