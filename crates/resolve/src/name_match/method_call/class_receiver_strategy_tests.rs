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
