//! A call on an instance named after its class.

use super::capitalized_receiver_strategy::capitalized_receiver_strategy;
use ::resolve_base::context::ResolutionContext;
use crate::test_support::swift_project;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::ResolvedBy;
use ::shared::EdgeKind;
use ::shared::Language;

#[test]
fn a_receiver_whose_capitalized_name_is_a_class() {
    let ctx = swift_project(&[(
        "Sources/A/Store.swift",
        "final class Store {\n    func contains(_ id: Int) -> Bool { false }\n}\nfinal class Bag {\n    func contains(_ id: Int) -> Bool { true }\n}\n",
    )]);
    let r = uref(
        "c",
        "store.contains",
        EdgeKind::Calls.into(),
        "Sources/A/Use.swift",
        Language::Swift,
        1,
    );
    let m = capitalized_receiver_strategy("store", "contains", &r, &ctx).expect("resolved");
    assert_eq!(
        (m.confidence, m.resolved_by, m.by_name),
        (0.8, ResolvedBy::InstanceMethod, true)
    );
    assert_eq!(
        ctx.get_node_by_id(&m.target_node_id)
            .unwrap()
            .qualified_name,
        "Store::contains"
    );
    assert!(capitalized_receiver_strategy("Store", "contains", &r, &ctx).is_none());
    assert!(capitalized_receiver_strategy("tape", "contains", &r, &ctx).is_none());
    assert!(capitalized_receiver_strategy("", "contains", &r, &ctx).is_none());
}

fn php(kind: ::shared::NodeKind, qn: &str, file: &str, start: u32, end: u32) -> ::shared::Node {
    let name = qn.rsplit("::").next().unwrap_or(qn);
    let mut n = ::resolve_base::test_support::node(qn, kind, name, qn, file, Language::Php, start);
    n.end_line = end;
    n
}

/// Two `Mailer`s, the vendor's indexed first; Drupal's `Theme`, which extends `Extension`; and, when `second_theme`,
/// another namespace's `Theme`.
fn php_project(second_theme: bool) -> ::resolve_base::context::MemoryContext {
    use ::shared::NodeKind::{Class, Method};
    let mut ctx = ::resolve_base::context::MemoryContext::default();
    let files = [
        ("lib/Mailer.php", "<?php\nnamespace Vendor\\Lib;\nclass Mailer {\n    function send() {}\n}\n"),
        ("src/Mail/Mailer.php", "<?php\nnamespace App\\Mail;\nclass Mailer {\n    function send() {}\n}\n"),
        ("src/Use.php", "<?php\nnamespace Drupal\\Mod;\nuse App\\Mail\\Mailer;\n$mailer->send();\n$theme->getName();\n"),
        ("core/Theme.php", "<?php\nnamespace Drupal\\Core;\nclass Theme extends Extension {\n    function own() {}\n}\n"),
        ("core/Extension.php", "<?php\nnamespace Drupal\\Core;\nclass Extension {\n    function getName() {}\n}\n"),
        ("other/Theme.php", "<?php\nnamespace Other;\nclass Theme {\n}\n"),
    ];
    for (path, text) in files {
        ctx.add_file(path, text);
    }
    let mut nodes = vec![
        php(Class, "Vendor\\Lib::Mailer", "lib/Mailer.php", 3, 5),
        php(Method, "Vendor\\Lib::Mailer::send", "lib/Mailer.php", 4, 4),
        php(Class, "App\\Mail::Mailer", "src/Mail/Mailer.php", 3, 5),
        php(Method, "App\\Mail::Mailer::send", "src/Mail/Mailer.php", 4, 4),
        php(Class, "Drupal\\Core::Theme", "core/Theme.php", 3, 5),
        php(Method, "Drupal\\Core::Theme::own", "core/Theme.php", 4, 4),
        php(Class, "Drupal\\Core::Extension", "core/Extension.php", 3, 5),
        php(Method, "Drupal\\Core::Extension::getName", "core/Extension.php", 4, 4),
    ];
    if second_theme {
        nodes.push(php(Class, "Other::Theme", "other/Theme.php", 3, 4));
    }
    for n in nodes {
        ctx.add_node(n);
    }
    ctx
}

/// Fork name-matcher.ts:25252-25253, 25274-25275: the class the file names first; a class it cannot name gives its own
/// method, or an inherited one only when it is the one PHP class of its name. Each row: a second `Theme` or not,
/// receiver, method, and the id of the method reached.
#[test]
fn a_php_receiver_named_after_a_class_the_file_names_first() {
    let r = uref("c", "send", EdgeKind::Calls.into(), "src/Use.php", Language::Php, 4);
    let rows = [
        (false, "mailer", "send", Some("App\\Mail::Mailer::send")),
        (false, "theme", "getName", Some("Drupal\\Core::Extension::getName")),
        (true, "theme", "getName", None),
        (true, "theme", "own", Some("Drupal\\Core::Theme::own")),
    ];
    for (second_theme, receiver, method, expected) in rows {
        let ctx = php_project(second_theme);
        let m = capitalized_receiver_strategy(receiver, method, &r, &ctx);
        if let Some(m) = &m {
            assert_eq!((m.confidence, m.resolved_by, m.by_name), (0.8, ResolvedBy::InstanceMethod, true));
        }
        assert_eq!(m.map(|m| m.target_node_id), expected.map(String::from), "{second_theme} {receiver}.{method}");
    }
}
