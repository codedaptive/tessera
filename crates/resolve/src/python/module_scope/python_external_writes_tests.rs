use super::python_external_writes;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

// Fork name-matcher.ts:1266-1306; the port reads no import aliases, so any production attribute write makes the type unknown.
#[test]
fn zut_external_production_attribute_write_is_unknown() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("svc.py", "x = C()\n");
    ctx.add_file("other.py", "svc.x = make()\n");
    let global = node("x", NodeKind::Variable, "x", "x", "svc.py", Language::Python, 1);
    let result = python_external_writes(&global, &ctx);
    assert!(result.unknown);
    assert!(result.writes.is_empty());
}

// Fork name-matcher.ts:1271-1294: test writers are recorded, rather than changing production types.
#[test]
fn zut_external_test_writer_is_recorded() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("svc.py", "x = C()\n");
    ctx.add_file("tests/test_svc.py", "svc.x = Fake()\n");
    let global = node("x", NodeKind::Variable, "x", "x", "svc.py", Language::Python, 1);
    let result = python_external_writes(&global, &ctx);
    assert!(!result.unknown);
    assert!(result.writes.is_empty());
    assert_eq!(result.writers.len(), 1);
    assert!(result.writers.contains("tests/test_svc.py"));
}

// Fork name-matcher.ts:1279-1294: dynamic production writes are unknown too.
#[test]
fn zut_external_production_dynamic_write_is_unknown() {
    for text in ["setattr(svc, 'x', C())", "patch.object(svc, \"x\", C())", "svc.__dict__['x'] = C()"] {
        let mut ctx = MemoryContext::default();
        ctx.add_file("svc.py", "x = C()\n");
        ctx.add_file("other.py", text);
        let global = node("x", NodeKind::Variable, "x", "x", "svc.py", Language::Python, 1);
        assert!(python_external_writes(&global, &ctx).unknown, "{text}");
    }
}
