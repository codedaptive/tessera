//! Fork `csharpSupertypesOf` (`name-matcher.ts:7964-7990`).

use super::csharp_supertypes_of::csharp_supertypes_of;
use crate::name_match::ExactNameMemo;
use ::resolve_base::test_support::{context_of, node};
use ::shared::{Language, NodeKind};

#[test]
fn csharp_supertypes_are_the_base_list_without_arguments_or_where() {
    let derived = node("d", NodeKind::Class, "Derived", "App::Derived", "d.cs", Language::Csharp, 2);
    let mut ctx = context_of(vec![derived]);
    let source = "namespace App;\npublic class Derived<T>\n  : Base<Dictionary<int, T>>, System.IDisposable\n";
    ctx.add_file("d.cs", &format!("{source}  where T : Thing {{\n}}\n"));
    let names = csharp_supertypes_of("Derived", &ctx, &ExactNameMemo::default());
    assert_eq!(*names, ["Base", "IDisposable"]);
}

#[test]
fn csharp_supertypes_join_partial_parts_and_skip_other_languages() {
    let nodes = vec![
        node("p1", NodeKind::Class, "Reader", "Reader", "a.cs", Language::Csharp, 1),
        node("p2", NodeKind::Class, "Reader", "Reader", "b.cs", Language::Csharp, 1),
        node("j", NodeKind::Class, "Reader", "Reader", "c.java", Language::Java, 1),
    ];
    let mut ctx = context_of(nodes);
    ctx.add_file("a.cs", "partial class Reader {\n}\n");
    ctx.add_file("b.cs", "partial class Reader : JsonReader {\n}\n");
    ctx.add_file("c.java", "class Reader : Other {\n}\n");
    assert_eq!(*csharp_supertypes_of("Reader", &ctx, &ExactNameMemo::default()), ["JsonReader"]);
}
