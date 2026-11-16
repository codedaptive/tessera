use super::express_framework::ExpressFramework;
use crate::frameworks::FrameworkResolver;
use crate::rust::RustMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language, ReferenceKind};

// Fork express.ts:113-115.
#[test]
fn zut_identity_and_languages() {
    assert_eq!(ExpressFramework.name(), "express");
    assert_eq!(ExpressFramework.languages(), Some(&[Language::Javascript, Language::Typescript][..]));
}

// Fork express.ts:117-119.
#[test]
fn zut_manifest_dependencies_detect() {
    for name in ["express", "fastify", "koa", "hapi", "@hapi/hapi"] {
        let mut ctx = MemoryContext::default();
        ctx.add_disk_file("package.json", &format!(r#"{{"dependencies":{{"{name}":"1"}}}}"#));
        assert_eq!(ExpressFramework.detect(&ctx), Ok(true), "{name}");
    }
}

// Fork express.ts:121-136.
#[test]
fn zut_detect_requires_candidate_path_and_content() {
    for path in ["src/routes.js", "src/controllers/user.js", "src/middleware/auth.js"] {
        for marker in ["express", "app.get", "router.get"] {
            let mut ctx = MemoryContext::default();
            ctx.add_file(path, marker);
            assert_eq!(ExpressFramework.detect(&ctx), Ok(true), "{path} {marker}");
        }
    }
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/other.js", "express app.get router.get");
    ctx.add_file("src/routes.js", "nothing here");
    assert_eq!(ExpressFramework.detect(&ctx), Ok(false));
}

// Fork express.ts:139-191; resolution is not ported.
#[test]
fn zut_resolution_is_not_ported() {
    let ctx = MemoryContext::default();
    let r = uref("caller", "UserController.list", ReferenceKind::Edge(EdgeKind::Calls), "app.js", Language::Javascript, 1);
    assert!(ExpressFramework.resolve(&r, &ctx, &RustMemo::default()).is_none());
}

// Fork express.ts:193-234.
#[test]
fn zut_extract_exposes_express_routes() {
    let result = ExpressFramework.extract("app.js", "app.get('/hello', handler)");
    assert_eq!(result.nodes[0].id, "route:app.js:1:GET:/hello");
    assert_eq!(result.references[0].reference_name, "handler");
}
