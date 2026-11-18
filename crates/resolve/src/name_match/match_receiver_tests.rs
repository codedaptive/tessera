//! Receiver dispatch and Python local type evidence.

use super::match_receiver::match_receiver;
use super::match_class_method;
use super::match_reference;
use super::ExactNameMemo;
use crate::rust::RustMemo;
use crate::driver::go::GoMemo;
use crate::swift::type_visibility::SwiftMemo;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::{ResolvedBy, UnresolvedRef};
use ::shared::{EdgeKind, Language, NodeKind};

fn fixture(source: &str, reference: &str, language: Language, line: u32) -> (MemoryContext, UnresolvedRef) {
    let mut ctx = MemoryContext::default();
    ctx.add_file("use.py", source);
    let mut caller = node("caller", NodeKind::Function, "run", "run", "use.py", language, 1);
    caller.end_line = line;
    ctx.add_node(caller);
    let r = uref("caller", reference, EdgeKind::Calls.into(), "use.py", language, line);
    (ctx, r)
}

fn class(ctx: &mut MemoryContext, name: &str, language: Language) {
    let mut cls = node(name, NodeKind::Class, name, name, "defs.py", language, 1);
    cls.end_line = 2;
    ctx.add_node(cls);
}

fn method(ctx: &mut MemoryContext, owner: &str, name: &str, language: Language) {
    let mut method = node(&format!("{owner}::{name}"), NodeKind::Method, name, &format!("{owner}::{name}"), "defs.py", language, 2);
    method.end_line = 2;
    ctx.add_node(method);
}

fn answer(ctx: &MemoryContext, r: &UnresolvedRef) -> Option<(String, ResolvedBy, f64)> {
    match_receiver(r, ctx, &SwiftMemo::default(), None, &JsImportResolver::new()).map(|m| (m.target_node_id, m.resolved_by, m.confidence))
}

// Fork name-matcher.ts:24834: a typed receiver resolves its method as an instance edge.
#[test]
fn zut_python_match_receiver_constructor_method() {
    let (mut ctx, r) = fixture("def run():\n    with lock:\n        kit = QueueKit(tmp)\n        kit.send()", "kit.send", Language::Python, 4);
    class(&mut ctx, "QueueKit", Language::Python);
    method(&mut ctx, "QueueKit", "send", Language::Python);
    assert_eq!(answer(&ctx, &r), Some(("QueueKit::send".into(), ResolvedBy::InstanceMethod, 0.9)));
}

// Fork name-matcher.ts:24834: JS typed receiver dispatch is unchanged.
#[test]
fn zut_python_match_receiver_preserves_js_dispatch() {
    let (mut ctx, r) = fixture("const kit = new QueueKit();\nkit.send();", "kit.send", Language::Javascript, 2);
    class(&mut ctx, "QueueKit", Language::Javascript);
    method(&mut ctx, "QueueKit", "send", Language::Javascript);
    assert_eq!(answer(&ctx, &r), Some(("QueueKit::send".into(), ResolvedBy::InstanceMethod, 0.9)));
}

mod integration {
    use super::*;

    fn new_receiver_fixture(language: Language) -> (MemoryContext, UnresolvedRef) {
        let mut ctx = MemoryContext::default();
        ctx.add_file("src/app.js", "import * as m from './m';\nnew m.Logger().info();\n");
        ctx.add_file("src/m.js", "export class Logger { info() {} }\n");
        ctx.add_file("src/decoy.js", "export class Logger { info() {} }\n");
        ctx.add_node(node("caller", NodeKind::Function, "run", "run", "src/app.js", language, 1));
        for (path, cls_id, method_id) in [
            ("src/decoy.js", "decoy-class", "decoy-info"),
            ("src/m.js", "imported-class", "imported-info"),
        ] {
            let mut cls = node(cls_id, NodeKind::Class, "Logger", "Logger", path, language, 1);
            cls.is_exported = Some(true);
            ctx.add_node(cls);
            ctx.add_node(node(method_id, NodeKind::Method, "info", "Logger::info", path, language, 1));
        }
        let r = uref("caller", "new m.Logger().info", EdgeKind::Calls.into(), "src/app.js", language, 2);
        (ctx, r)
    }

    macro_rules! new_receiver_language_test {
        ($name:ident, $language:expr) => {
            // Fork name-matcher.ts:31200-31210,32915-32926: a new receiver uses the imported class.
            #[test]
            fn $name() {
                let (ctx, r) = new_receiver_fixture($language);
                assert_eq!(answer(&ctx, &r), Some(("imported-info".into(), ResolvedBy::InstanceMethod, 0.9)));
            }
        };
    }

    new_receiver_language_test!(zit_new_receiver_javascript_imported_class, Language::Javascript);
    new_receiver_language_test!(zit_new_receiver_typescript_imported_class, Language::Typescript);
    new_receiver_language_test!(zit_new_receiver_tsx_imported_class, Language::Tsx);
    new_receiver_language_test!(zit_new_receiver_jsx_imported_class, Language::Jsx);

    // Fork name-matcher.ts:32915-32924: Python has its own factory-chain path; the port's new-receiver wiring is JS-only.
    #[test]
    fn zit_new_receiver_python_is_not_dispatched_as_javascript() {
        let (ctx, r) = new_receiver_fixture(Language::Python);
        assert_eq!(answer(&ctx, &r), None);
    }

    // Fork name-matcher.ts:31165,31200-31203,32925-32926: a gate hit with an invalid shape returns no receiver.
    #[test]
    fn zit_new_receiver_invalid_shape_stops_class_fallback() {
        let (mut ctx, r) = fixture("new a(b)().c();", "new a(b)().c", Language::Javascript, 1);
        class(&mut ctx, "a", Language::Javascript);
        method(&mut ctx, "a", "c", Language::Javascript);
        assert_eq!(answer(&ctx, &r), None);
    }

    // Fork name-matcher.ts:31200-31210,32925-32926: another class's method cannot satisfy a missing receiver class.
    #[test]
    fn zit_new_receiver_missing_class_does_not_bind_other_method() {
        let (mut ctx, r) = fixture("new Missing().info();", "new Missing().info", Language::Javascript, 1);
        class(&mut ctx, "Other", Language::Javascript);
        method(&mut ctx, "Other", "info", Language::Javascript);
        assert_eq!(answer(&ctx, &r), None);
    }

    // Fork name-matcher.ts:24896: an undeclared inferred type stops the receiver fallback.
    #[test]
    fn zit_python_match_receiver_undeclared_type_stops_fallback() {
        let (mut ctx, r) = fixture("def run():\n    p = Path(x)\n    p.exists()", "p.exists", Language::Python, 3);
        class(&mut ctx, "p", Language::Python);
        method(&mut ctx, "p", "exists", Language::Python);
        assert_eq!(super::match_class_method(&r, &ctx).map(|m| m.target_node_id), Some("p::exists".into()));
        assert_eq!(answer(&ctx, &r), None);
    }

    // Fork name-matcher.ts:24834,24896: a project type lacking the method leaves class fallback open.
    #[test]
    fn zit_python_match_receiver_declared_type_without_method_falls_back() {
        let (mut ctx, r) = fixture("def run():\n    kit = QueueKit(tmp)\n    kit.missing()", "kit.missing", Language::Python, 3);
        class(&mut ctx, "QueueKit", Language::Python);
        class(&mut ctx, "kit", Language::Python);
        method(&mut ctx, "kit", "missing", Language::Python);
        assert_eq!(answer(&ctx, &r), Some(("kit::missing".into(), ResolvedBy::QualifiedName, 0.9)));
    }

    // Fork name-matcher.ts:24503,24985: dotted Python attribute receivers are not the local typed step.
    #[test]
    fn zit_python_match_receiver_dotted_attribute_stays_open() {
        let (mut ctx, r) = fixture("def run():\n        self.h = Handler()\n        self.h.execute()", "self.h.execute", Language::Python, 3);
        class(&mut ctx, "Handler", Language::Python);
        method(&mut ctx, "Handler", "execute", Language::Python);
        let got = answer(&ctx, &r);
        assert_ne!(got, Some(("Handler::execute".into(), ResolvedBy::InstanceMethod, 0.9)));
        assert_eq!(got, None);
    }

    fn module_case(source: &str, caller_line: u32, call_line: u32) -> (MemoryContext, UnresolvedRef) {
        let mut ctx = MemoryContext::default();
        ctx.add_file("svc.py", source);
        let mut cls = node("SceneService", NodeKind::Class, "SceneService", "SceneService", "svc.py", Language::Python, 1);
        cls.end_line = 2;
        ctx.add_node(cls);
        let mut delete = node("SceneService::delete", NodeKind::Method, "delete", "SceneService::delete", "svc.py", Language::Python, 2);
        delete.end_line = 2;
        ctx.add_node(delete);
        ctx.add_node(node("global", NodeKind::Variable, "_svc", "_svc", "svc.py", Language::Python, 3));
        let mut caller = node("caller", NodeKind::Function, "run", "run", "svc.py", Language::Python, caller_line);
        caller.end_line = call_line;
        ctx.add_node(caller);
        let r = uref("caller", "_svc.delete", EdgeKind::Calls.into(), "svc.py", Language::Python, call_line);
        (ctx, r)
    }

    // Fork name-matcher.ts:1387,24653-24656: a typed module global identifies its method.
    #[test]
    fn zit_python_global_constructor_resolves_method() {
        let (ctx, r) = module_case("class SceneService:\n    def delete(self, x): pass\n_svc = SceneService()\ndef run():\n    _svc.delete(x)\n", 4, 5);
        assert_eq!(answer(&ctx, &r), Some(("SceneService::delete".into(), ResolvedBy::InstanceMethod, 0.9)));
    }

    // Fork name-matcher.ts:1266-1306; the port reads no import aliases, so a production attribute write makes the type unknown.
    #[test]
    fn zit_python_global_external_production_write_leaves_class_fallback() {
        let (mut ctx, r) = module_case("class SceneService:\n    def delete(self, x): pass\n_svc = SceneService()\ndef run():\n    _svc.delete(x)\n", 4, 5);
        ctx.add_file("other.py", "import svc\nsvc._svc = make()\n");
        class(&mut ctx, "_svc", Language::Python);
        method(&mut ctx, "_svc", "delete", Language::Python);
        assert_eq!(super::match_class_method(&r, &ctx).map(|m| (m.target_node_id, m.resolved_by, m.confidence)), Some(("_svc::delete".into(), ResolvedBy::QualifiedName, 0.9)));
        assert_eq!(answer(&ctx, &r), Some(("_svc::delete".into(), ResolvedBy::QualifiedName, 0.9)));
    }

    // Fork name-matcher.ts:1092-1109,1145-1165: explicit global writes supply the type.
    #[test]
    fn zit_python_global_function_assignment_resolves_method() {
        let (mut ctx, r) = module_case("class SceneService:\n    def delete(self, x): pass\n_svc = None\ndef setup():\n    global _svc\n    _svc = SceneService()\ndef run():\n    _svc.delete(x)\n", 7, 8);
        let mut setup = node("setup", NodeKind::Function, "setup", "setup", "svc.py", Language::Python, 4);
        setup.end_line = 6;
        ctx.add_node(setup);
        assert_eq!(answer(&ctx, &r), Some(("SceneService::delete".into(), ResolvedBy::InstanceMethod, 0.9)));
    }

    // Fork name-matcher.ts:695-712,24588-24639: a local constructor wins over the global.
    #[test]
    fn zit_python_local_constructor_wins_over_global() {
        let (mut ctx, r) = module_case("class SceneService:\n    def delete(self, x): pass\n_svc = SceneService()\ndef run():\n    _svc = Other()\n    _svc.delete(x)\n", 4, 6);
        class(&mut ctx, "Other", Language::Python);
        method(&mut ctx, "Other", "delete", Language::Python);
        assert_eq!(answer(&ctx, &r), Some(("Other::delete".into(), ResolvedBy::InstanceMethod, 0.9)));
    }

    // Fork name-matcher.ts:695-712: a parameter shadows the module global.
    #[test]
    fn zit_python_global_shadowed_by_parameter() {
        let (ctx, r) = module_case("class SceneService:\n    def delete(self, x): pass\n_svc = SceneService()\ndef run(_svc):\n    _svc.delete(x)\n", 4, 5);
        assert_eq!(answer(&ctx, &r), None);
    }

    // Fork name-matcher.ts:1408: a candidate class without the member prevents an edge.
    #[test]
    fn zit_python_global_candidate_without_method_has_no_edge() {
        let (mut ctx, r) = module_case("class SceneService:\n    def delete(self, x): pass\n_svc = SceneService()\ndef setup():\n    global _svc\n    _svc = Other()\ndef run():\n    _svc.delete(x)\nclass Other:\n    pass\n", 7, 8);
        let mut setup = node("setup", NodeKind::Function, "setup", "setup", "svc.py", Language::Python, 4);
        setup.end_line = 6;
        ctx.add_node(setup);
        let mut other = node("Other", NodeKind::Class, "Other", "Other", "svc.py", Language::Python, 9);
        other.end_line = 10;
        ctx.add_node(other);
        assert_eq!(answer(&ctx, &r), None);
    }

    // Fork name-matcher.ts:1412-1413: properties cannot be a global receiver call target.
    #[test]
    fn zit_python_global_property_has_no_edge() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("svc.py", "class SceneService:\n    @property\n    def delete(self): pass\n_svc = SceneService()\ndef run():\n    _svc.delete(x)\n");
        let mut cls = node("SceneService", NodeKind::Class, "SceneService", "SceneService", "svc.py", Language::Python, 1);
        cls.end_line = 3;
        ctx.add_node(cls);
        let mut delete = node("SceneService::delete", NodeKind::Method, "delete", "SceneService::delete", "svc.py", Language::Python, 3);
        delete.end_line = 3;
        ctx.add_node(delete);
        ctx.add_node(node("global", NodeKind::Variable, "_svc", "_svc", "svc.py", Language::Python, 4));
        let mut caller = node("caller", NodeKind::Function, "run", "run", "svc.py", Language::Python, 5);
        caller.end_line = 6;
        ctx.add_node(caller);
        let r = uref("caller", "_svc.delete", EdgeKind::Calls.into(), "svc.py", Language::Python, 6);
        assert_eq!(answer(&ctx, &r), None);
    }

    fn outside_case() -> (MemoryContext, UnresolvedRef) {
        let mut ctx = MemoryContext::default();
        ctx.add_file("use.py", "import subprocess\ndef run():\n    subprocess.run(x)\n");
        let mut caller = node("caller", NodeKind::Function, "run", "run", "use.py", Language::Python, 2);
        caller.end_line = 3;
        ctx.add_node(caller);
        let r = uref("caller", "subprocess.run", EdgeKind::Calls.into(), "use.py", Language::Python, 3);
        (ctx, r)
    }

    // Fork name-matcher.ts:24648,4951-4975: external module imports suppress receiver fallback.
    #[test]
    fn zit_python_outside_module_stops_class_fallback() {
        let (mut ctx, r) = outside_case();
        class(&mut ctx, "subprocess", Language::Python);
        method(&mut ctx, "subprocess", "run", Language::Python);
        assert_eq!(super::match_class_method(&r, &ctx).map(|m| m.target_node_id), Some("subprocess::run".into()));
        assert_eq!(answer(&ctx, &r), None);
    }

    // Fork name-matcher.ts:4918-4941,4961-4975: a project module does not trigger the outside refusal.
    #[test]
    fn zit_python_project_module_keeps_class_fallback() {
        let (mut ctx, r) = outside_case();
        ctx.add_file("subprocess.py", "");
        class(&mut ctx, "subprocess", Language::Python);
        method(&mut ctx, "subprocess", "run", Language::Python);
        assert_eq!(answer(&ctx, &r), Some(("subprocess::run".into(), ResolvedBy::QualifiedName, 0.9)));
    }

    // Fork name-matcher.ts:4743-4774,24639: a reachable fixture types its test parameter.
    #[test]
    fn zit_python_fixture_parameter_resolves_method() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("conftest.py", "@pytest.fixture\ndef runner():\n    return CliRunner()\n");
        let mut f = node("fixture", NodeKind::Function, "runner", "runner", "conftest.py", Language::Python, 2);
        f.end_line = 3;
        ctx.add_node(f);
        ctx.add_file("tests/test_cli.py", "def test_x(runner):\n    runner.invoke(a)\n");
        let mut caller = node("caller", NodeKind::Function, "test_x", "test_x", "tests/test_cli.py", Language::Python, 1);
        caller.end_line = 2;
        ctx.add_node(caller);
        class(&mut ctx, "CliRunner", Language::Python);
        method(&mut ctx, "CliRunner", "invoke", Language::Python);
        let r = uref("caller", "runner.invoke", EdgeKind::Calls.into(), "tests/test_cli.py", Language::Python, 2);
        assert_eq!(answer(&ctx, &r), Some(("CliRunner::invoke".into(), ResolvedBy::InstanceMethod, 0.9)));
    }

    // Fork name-matcher.ts:4964-4967: a module-level rebinding lifts outside-module refusal.
    #[test]
    fn zit_python_outside_module_rebound_at_module_scope() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("use.py", "import subprocess\nsubprocess = Wrapper()\ndef run():\n    subprocess.run(x)\n");
        let mut caller = node("caller", NodeKind::Function, "run", "run", "use.py", Language::Python, 3);
        caller.end_line = 4;
        ctx.add_node(caller);
        class(&mut ctx, "subprocess", Language::Python);
        method(&mut ctx, "subprocess", "run", Language::Python);
        let r = uref("caller", "subprocess.run", EdgeKind::Calls.into(), "use.py", Language::Python, 4);
        assert_eq!(answer(&ctx, &r), Some(("subprocess::run".into(), ResolvedBy::QualifiedName, 0.9)));
    }

    // Fork name-matcher.ts:32932-32937: a no-target receiver does not stop exact-name matching.
    #[test]
    fn zit_python_outside_module_no_target_still_runs_exact_name() {
        let (mut ctx, r) = outside_case();
        class(&mut ctx, "subprocess", Language::Python);
        method(&mut ctx, "subprocess", "run", Language::Python);
        let mut exact = node("exact", NodeKind::Function, "subprocess.run", "unrelated", "defs.py", Language::Python, 4);
        exact.end_line = 4;
        ctx.add_node(exact);
        assert_eq!(answer(&ctx, &r), None);
        let got = match_reference(&r, &ctx, &SwiftMemo::default(), &RustMemo::default(), &ExactNameMemo::default(), &GoMemo::default(), &JsImportResolver::new())
            .map(|m| (m.target_node_id, m.resolved_by, m.confidence));
        assert_eq!(got, Some(("exact".into(), ResolvedBy::ExactMatch, 0.9)));
    }

    fn fixture_case(fixture_path: &str, returned: &str, test_source: &str, call_line: u32) -> (MemoryContext, UnresolvedRef) {
        let mut ctx = MemoryContext::default();
        ctx.add_file(fixture_path, &format!("@pytest.fixture\ndef runner():\n    return {returned}()\n"));
        let mut f = node("fixture", NodeKind::Function, "runner", "runner", fixture_path, Language::Python, 2);
        f.end_line = 3;
        ctx.add_node(f);
        ctx.add_file("tests/test_cli.py", test_source);
        let mut caller = node("caller", NodeKind::Function, "test_x", "test_x", "tests/test_cli.py", Language::Python, 1);
        caller.end_line = call_line;
        ctx.add_node(caller);
        let r = uref("caller", "runner.invoke", EdgeKind::Calls.into(), "tests/test_cli.py", Language::Python, call_line);
        (ctx, r)
    }

    // Fork name-matcher.ts:4743-4774,24896: an undeclared fixture return type stops class fallback.
    #[test]
    fn zit_python_fixture_undeclared_type_stops_class_fallback() {
        let (mut ctx, r) = fixture_case("conftest.py", "Outside", "def test_x(runner):\n    runner.invoke(a)\n", 2);
        class(&mut ctx, "runner", Language::Python);
        method(&mut ctx, "runner", "invoke", Language::Python);
        assert_eq!(super::match_class_method(&r, &ctx).map(|m| m.target_node_id), Some("runner::invoke".into()));
        assert_eq!(answer(&ctx, &r), None);
    }

    // Fork name-matcher.ts:4701-4708: a sibling conftest is out of reach.
    #[test]
    fn zit_python_fixture_sibling_conftest_is_not_in_reach() {
        let (mut ctx, r) = fixture_case("sibling/conftest.py", "CliRunner", "def test_x(runner):\n    runner.invoke(a)\n", 2);
        class(&mut ctx, "CliRunner", Language::Python);
        method(&mut ctx, "CliRunner", "invoke", Language::Python);
        assert_eq!(answer(&ctx, &r), None);
    }

    // Fork name-matcher.ts:24588-24639: local receiver inference runs before fixture inference.
    #[test]
    fn zit_python_local_type_wins_over_fixture() {
        let (mut ctx, r) = fixture_case("conftest.py", "CliRunner", "def test_x(runner):\n    runner = Other()\n    runner.invoke(a)\n", 3);
        class(&mut ctx, "CliRunner", Language::Python);
        method(&mut ctx, "CliRunner", "invoke", Language::Python);
        class(&mut ctx, "Other", Language::Python);
        method(&mut ctx, "Other", "invoke", Language::Python);
        assert_eq!(answer(&ctx, &r), Some(("Other::invoke".into(), ResolvedBy::InstanceMethod, 0.9)));
    }

    // Fork name-matcher.ts:24834,32270-32275: typed dispatch crosses language and self-target gates.
    #[test]
    fn zit_python_match_receiver_reference_resolves_instance_method() {
        let (mut ctx, r) = fixture("def run():\n    with lock:\n        kit = QueueKit(tmp)\n        kit.send()", "kit.send", Language::Python, 4);
        class(&mut ctx, "QueueKit", Language::Python);
        method(&mut ctx, "QueueKit", "send", Language::Python);
        let got = match_reference(&r, &ctx, &SwiftMemo::default(), &RustMemo::default(), &ExactNameMemo::default(), &GoMemo::default(), &JsImportResolver::new())
            .map(|m| (m.target_node_id, m.resolved_by, m.confidence));
        assert_eq!(got, Some(("QueueKit::send".into(), ResolvedBy::InstanceMethod, 0.9)));
    }
}
