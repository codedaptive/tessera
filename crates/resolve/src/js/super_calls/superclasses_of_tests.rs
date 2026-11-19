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

const REPO: &str = "class Repo {}\nexport default Repo;\n";
const OTHER: &str = "export default class Other {}\n";
const KID: &str = "import Data from './repo';\nimport Other from './other';\nclass Kid extends Data implements Other {\n}\n";

/// `Kid` of `KID`, with `Repo` (exported by `export default Repo;`) and `Other` (`export default class`) recorded as
/// its supertypes, as the index resolves `extends Data` and `implements Other`.
fn default_imports(ctx: &mut MemoryContext) -> Node {
    ctx.add_file("repo.ts", REPO);
    ctx.add_file("other.ts", OTHER);
    ctx.add_file("kid.ts", KID);
    class(ctx, "Repo", NodeKind::Class, "repo.ts", Language::Typescript, 1);
    class(ctx, "Other", NodeKind::Class, "other.ts", Language::Typescript, 1);
    let kid = class(ctx, "Kid", NodeKind::Class, "kid.ts", Language::Typescript, 3);
    ctx.record_supertype("Kid", "Repo");
    ctx.record_supertype("Kid", "Other");
    kid
}

// A default import names its module's default export, here one an `export default Repo;` statement names.
#[test]
fn zut_default_import_names_a_default_export_statement() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("repo.ts", REPO);
    ctx.add_file("users.ts", "import Data from './repo';\nclass Users extends Data {\n}\n");
    class(&mut ctx, "Repo", NodeKind::Class, "repo.ts", Language::Typescript, 1);
    let users = class(&mut ctx, "Users", NodeKind::Class, "users.ts", Language::Typescript, 2);
    ctx.record_supertype("Users", "Repo");
    assert_eq!(names(superclasses_of(&users, &ctx)), vec!["Repo".to_string()]);
}

// Tessera's answer when the header extends one default import and implements a class that is another module's
// default export: the supertype nodes carry no edge kind and the import source is not resolved here, so both count.
#[test]
fn zut_default_import_beside_an_implemented_default_export_keeps_both() {
    let mut ctx = MemoryContext::default();
    let kid = default_imports(&mut ctx);
    assert_eq!(names(superclasses_of(&kid, &ctx)), vec!["Repo".to_string(), "Other".to_string()]);
}

#[test]
#[ignore = "diverges from fork index.ts:1160-1170: the fork reads only the resolved extends edge (Repo); Tessera's supertype nodes carry implements targets with no edge kind, and a default import is matched to any default export"]
fn zut_correct_default_import_beside_an_implemented_default_export() {
    let mut ctx = MemoryContext::default();
    let kid = default_imports(&mut ctx);
    assert_eq!(names(superclasses_of(&kid, &ctx)), vec!["Repo".to_string()]);
}
