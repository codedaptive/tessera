use super::match_ts_this_field_call::match_ts_this_field_call;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, NodeKind};

fn add(ctx: &mut MemoryContext, file: &str, kind: NodeKind, name: &str, qn: &str, start: u32, end: u32) {
    let mut n = node(qn, kind, name, qn, file, Language::Typescript, start);
    n.end_line = end;
    n.is_exported = Some(true);
    ctx.add_node(n);
}

fn fixture() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/base_remote.ts", BASE_REMOTE);
    ctx.add_file("src/sub_remote.ts", SUB_REMOTE);
    for (kind, name, qn, start, end) in [
        (NodeKind::Class, "Ledger", "Ledger", 1, 3),
        (NodeKind::Method, "record", "Ledger::record", 2, 2),
        (NodeKind::Class, "RemoteBase", "RemoteBase", 5, 7),
    ] { add(&mut ctx, "src/base_remote.ts", kind, name, qn, start, end); }
    for (kind, name, qn, start, end) in [
        (NodeKind::Class, "RemoteChild", "RemoteChild", 4, 8),
        (NodeKind::Method, "book", "RemoteChild::book", 5, 7),
        (NodeKind::Class, "AliasChild", "AliasChild", 10, 14),
        (NodeKind::Method, "book", "AliasChild::book", 11, 13),
    ] { add(&mut ctx, "src/sub_remote.ts", kind, name, qn, start, end); }
    ctx
}

// The base is resolved through its file's import; Ledger is declared beside RemoteBase.
// Fork :30919-30938 resolves the base import; :31028-31030 looks Ledger up from the base's file.
#[test] fn zut_base_walk_imported_base() {
    let ctx = fixture();
    let r = uref("RemoteChild::book", "this.ledger.record", EdgeKind::Calls.into(), "src/sub_remote.ts", Language::Typescript, 6);
    let found = match_ts_this_field_call("ledger", "record", &r, &ctx, &JsImportResolver::new());
    assert_eq!(found.map(|r| (r.target_node_id, r.confidence, r.resolved_by)), Some(("Ledger::record".into(), 0.85, ResolvedBy::InstanceMethod)));
}

// Fork :30919-30938 resolves the imported alias to RemoteBase.
#[test] fn zut_base_walk_aliased_imported_base() {
    let ctx = fixture();
    let r = uref("AliasChild::book", "this.ledger.record", EdgeKind::Calls.into(), "src/sub_remote.ts", Language::Typescript, 12);
    let found = match_ts_this_field_call("ledger", "record", &r, &ctx, &JsImportResolver::new());
    assert_eq!(found.map(|r| (r.target_node_id, r.confidence, r.resolved_by)), Some(("Ledger::record".into(), 0.85, ResolvedBy::InstanceMethod)));
}

// Fork :30919-30938: a package import that resolves to nothing supplies no base,
// not even the same-file MissingBase.
#[test] fn zut_base_walk_unresolved_package_base() {
    let mut ctx = MemoryContext::default();
    let file = "src/package.ts";
    ctx.add_file(file, "import { MissingBase } from 'missing-package';\nclass Child extends MissingBase {\n run() { this.x.use(); }\n}\nclass MissingBase {\n x: Target;\n}\nclass Target {\n use() {}\n}\n");
    add(&mut ctx, file, NodeKind::Class, "Child", "Child", 2, 4);
    add(&mut ctx, file, NodeKind::Method, "run", "Child::run", 3, 3);
    add(&mut ctx, file, NodeKind::Class, "MissingBase", "MissingBase", 5, 7);
    add(&mut ctx, file, NodeKind::Class, "Target", "Target", 8, 10);
    add(&mut ctx, file, NodeKind::Method, "use", "Target::use", 9, 9);
    let r = uref("Child::run", "this.x.use", EdgeKind::Calls.into(), file, Language::Typescript, 3);
    assert!(match_ts_this_field_call("x", "use", &r, &ctx, &JsImportResolver::new()).is_none());
}

const BASE_REMOTE: &str = r#"export class Ledger {
  record(): void {}
}

export class RemoteBase {
  constructor(protected ledger: Ledger) {}
}
"#;

const SUB_REMOTE: &str = r#"import { RemoteBase } from './base_remote';
import { RemoteBase as AliasBase } from './base_remote';

export class RemoteChild extends RemoteBase {
  book(): void {
    this.ledger.record();
  }
}

export class AliasChild extends AliasBase {
  book(): void {
    this.ledger.record();
  }
}
"#;
