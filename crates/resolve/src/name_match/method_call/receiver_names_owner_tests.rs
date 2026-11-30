//! A receiver named after a method's owner. Dart rows from fork name-matcher.ts:6878-6894.

use super::receiver_names_owner::receiver_names_owner;
use ::resolve_base::test_support::{context_of, node};
use ::shared::Language;
use ::shared::NodeKind;

#[test]
fn a_shared_word_or_the_owners_name() {
    let m = node(
        "m",
        NodeKind::Method,
        "sorted",
        "TopKHeap::sorted",
        "A.swift",
        Language::Swift,
        1,
    );
    let ctx = context_of(vec![]);
    assert!(receiver_names_owner("heap", &m, &ctx));
    assert!(receiver_names_owner("topKHeap", &m, &ctx));
    assert!(!receiver_names_owner("arr", &m, &ctx));
}

#[test]
fn zut_dart_extension_is_owned_by_its_on_type() {
    let file = "lib/ext.dart";
    let source = [
        "class Box {",
        "  void endsWith() {}",
        "}",
        "extension RxStringExt on Rx<String> {",
        "  bool endsWith(String s) => true;",
        "}",
        "extension StringX on String {",
        "  bool endsWith(String s) => true;",
        "}",
    ]
    .join("\n");
    let rx_ext = node("x1", NodeKind::Class, "RxStringExt", "RxStringExt", file, Language::Dart, 4);
    let string_x = node("x2", NodeKind::Class, "StringX", "StringX", file, Language::Dart, 7);
    let class_box = node("c", NodeKind::Class, "Box", "Box", file, Language::Dart, 1);
    let mut ctx = context_of(vec![rx_ext, string_x, class_box]);
    ctx.add_disk_file(file, &source);
    let method = |owner: &str| {
        let qualified_name = format!("{owner}::endsWith");
        node("m", NodeKind::Method, "endsWith", &qualified_name, file, Language::Dart, 2)
    };
    for (receiver, owner, names) in [
        // `on Rx<String>` reads `RxString`: `ext` shares no word with it, though it does with `RxStringExt`.
        ("ext", "RxStringExt", false),
        ("rxString", "RxStringExt", true),
        // `on String`: `string` names it; `stringx`, the extension's own name, does not.
        ("string", "StringX", true),
        ("stringx", "StringX", false),
        // A class method falls back to the owner's own words.
        ("box", "Box", true),
        ("ext", "Box", false),
    ] {
        assert_eq!(receiver_names_owner(receiver, &method(owner), &ctx), names, "{receiver} on {owner}");
    }
}
