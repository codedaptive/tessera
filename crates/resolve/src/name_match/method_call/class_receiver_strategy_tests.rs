//! A call through a class named like its receiver.

use super::class_receiver_strategy::class_receiver_strategy;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::context::ResolutionContext;
use crate::test_support::swift_project;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::ResolvedBy;
use ::shared::EdgeKind;
use ::shared::Language;

fn project() -> MemoryContext {
    swift_project(&[
        (
            "Sources/A/Base.swift",
            "class Base {\n    func check() {}\n}\n",
        ),
        (
            "Sources/A/Logger.swift",
            "class Logger: Base {\n    func log() {}\n}\n",
        ),
        (
            "Sources/B/Logger.swift",
            "class Logger {\n    func log() {}\n}\n",
        ),
    ])
}

fn reached(ctx: &MemoryContext, receiver: &str, method: &str, file: &str) -> Option<(String, f64)> {
    let r = uref("c", "x", EdgeKind::Calls.into(), file, Language::Swift, 1);
    let m = class_receiver_strategy(receiver, method, &r, ctx)?;
    assert_eq!(m.resolved_by, ResolvedBy::QualifiedName);
    let n = ctx.get_node_by_id(&m.target_node_id)?;
    Some((
        format!("{}@{}", n.qualified_name, n.file_path),
        m.confidence,
    ))
}

#[test]
fn the_call_sites_files_class_first() {
    let ctx = project();
    assert_eq!(
        reached(&ctx, "Logger", "log", "Sources/B/Logger.swift"),
        Some(("Logger::log@Sources/B/Logger.swift".into(), 0.85))
    );
    assert_eq!(
        reached(&ctx, "Logger", "log", "Sources/C/Use.swift"),
        Some(("Logger::log@Sources/A/Logger.swift".into(), 0.85))
    );
}

#[test]
fn an_inherited_method_through_the_class() {
    let ctx = project();
    assert_eq!(
        reached(&ctx, "Logger", "check", "Sources/C/Use.swift"),
        Some(("Base::check@Sources/A/Base.swift".into(), 0.85))
    );
}

#[test]
fn no_class_of_the_name_or_no_such_method() {
    let ctx = project();
    assert_eq!(reached(&ctx, "logger", "log", "Sources/C/Use.swift"), None);
    assert_eq!(reached(&ctx, "Logger", "gone", "Sources/C/Use.swift"), None);
}

fn php(kind: ::shared::NodeKind, qn: &str, file: &str, start: u32, end: u32) -> ::shared::Node {
    let name = qn.rsplit("::").next().unwrap_or(qn);
    let mut n = ::resolve_base::test_support::node(qn, kind, name, qn, file, Language::Php, start);
    n.end_line = end;
    n
}

/// Two `Mailer`s, the vendor's indexed first; a Laravel facade `Pay` for `Payments`; and a test suite's `FakeMailer`,
/// whose `send` only its parent declares.
fn php_project() -> MemoryContext {
    use ::shared::NodeKind::{Class, Method};
    let mut ctx = MemoryContext::default();
    let files = [
        ("lib/Mailer.php", "<?php\nnamespace Vendor\\Lib;\nclass Mailer {\n    function send() {}\n}\n"),
        ("src/Mail/Mailer.php", "<?php\nnamespace App\\Mail;\nclass Mailer {\n    function send() {}\n}\n"),
        ("src/Http/Controller.php", "<?php\nnamespace App\\Http;\nuse App\\Mail\\Mailer;\nMailer::send();\n"),
        ("src/Facades/Pay.php", "<?php\nnamespace App\\Facades;\nuse Illuminate\\Support\\Facades\\Facade;\nuse App\\Services\\Payments;\nclass Pay extends Facade {\n    protected static function getFacadeAccessor() {\n        return Payments::class;\n    }\n}\n"),
        ("src/Services/Payments.php", "<?php\nnamespace App\\Services;\nclass Payments {\n    function charge() {}\n}\n"),
        ("src/Mail/BaseMailer.php", "<?php\nnamespace App\\Mail;\nclass BaseMailer {\n    function queue() {}\n}\n"),
        ("tests/FakeMailer.php", "<?php\nnamespace App\\Mail;\nclass FakeMailer extends BaseMailer {\n}\n"),
    ];
    for (path, text) in files {
        ctx.add_file(path, text);
    }
    for n in [
        php(Class, "Vendor\\Lib::Mailer", "lib/Mailer.php", 3, 5),
        php(Method, "Vendor\\Lib::Mailer::send", "lib/Mailer.php", 4, 4),
        php(Class, "App\\Mail::Mailer", "src/Mail/Mailer.php", 3, 5),
        php(Method, "App\\Mail::Mailer::send", "src/Mail/Mailer.php", 4, 4),
        php(Class, "App\\Facades::Pay", "src/Facades/Pay.php", 5, 9),
        php(Method, "App\\Facades::Pay::getFacadeAccessor", "src/Facades/Pay.php", 6, 8),
        php(Class, "App\\Services::Payments", "src/Services/Payments.php", 3, 5),
        php(Method, "App\\Services::Payments::charge", "src/Services/Payments.php", 4, 4),
        php(Class, "App\\Mail::BaseMailer", "src/Mail/BaseMailer.php", 3, 5),
        php(Method, "App\\Mail::BaseMailer::queue", "src/Mail/BaseMailer.php", 4, 4),
        php(Class, "App\\Mail::FakeMailer", "tests/FakeMailer.php", 3, 4),
    ] {
        ctx.add_node(n);
    }
    ctx
}

/// Fork name-matcher.ts:25124-25127, 25165-25166, 25170: the class the file names first, a facade's target's method,
/// and no supertype's method after the loop. Each row: receiver, method, and the method reached with its confidence.
#[test]
fn a_php_class_the_file_names_or_a_facade_and_no_inherited_guess() {
    let ctx = php_project();
    let r = uref("c", "send", EdgeKind::Calls.into(), "src/Http/Controller.php", Language::Php, 4);
    let rows = [
        ("Mailer", "send", Some(("App\\Mail::Mailer::send", 0.85))),
        ("Pay", "charge", Some(("App\\Services::Payments::charge", 0.85))),
        ("Pay", "refund", None),
        // Production code never names the test suite's `FakeMailer`; its parent's `queue` is not guessed after.
        ("FakeMailer", "queue", None),
    ];
    for (receiver, method, expected) in rows {
        let m = class_receiver_strategy(receiver, method, &r, &ctx);
        if let Some(m) = &m {
            assert_eq!(m.resolved_by, ResolvedBy::QualifiedName, "{receiver}::{method}");
        }
        let got = m.map(|m| (m.target_node_id, m.confidence));
        assert_eq!(got, expected.map(|(id, c)| (id.to_string(), c)), "{receiver}::{method}");
    }
}
