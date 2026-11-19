//! CommonJS forwarding and export-clause binding through the resolve zone.

use ::shared::EdgeKind;

use crate::support::Project;

#[test]
fn zit_commonjs_name_wins_over_exported_neighbour() {
    let p = Project::new()
        // Supply the exported assignment node that the lightweight scanner does not create.
        .src("lib.js", "export function helper() {}\n")
        .src("lib.js", "exports.helper = function helper() {};\nfunction main() {}\nmodule.exports = main;\n")
        .src("use.mjs", "import main from './lib.js';\nmain();\n");
    assert_eq!(
        p.call_edges("use.mjs", "use.mjs", "main"),
        [(EdgeKind::Calls, "main@lib.js".to_string())]
    );
}

#[test]
fn zit_missing_commonjs_forward_has_no_call_edge() {
    let p = Project::new()
        .src("fwd.js", "exports.guess = function guess() {};\nmodule.exports = require('./missing');\n")
        .src("use.mjs", "import fwd from './fwd.js';\nfwd();\n");
    assert_eq!(p.call_edges("use.mjs", "use.mjs", "fwd"), []);
}

#[test]
fn zit_namespace_member_reaches_forwarded_commonjs_module() {
    let p = Project::new()
        .src("nsfwd.js", "module.exports = require('./real');\n")
        .src("real.js", "function foo() {}\nmodule.exports = { foo };\n")
        .src("use.mjs", "import * as ns from './nsfwd.js';\nns.foo();\n");
    assert_eq!(
        p.call_edges("use.mjs", "use.mjs", "ns.foo"),
        [(EdgeKind::Calls, "foo@real.js".to_string())]
    );
}

#[test]
fn zit_export_alias_calls_module_function_not_method() {
    let p = Project::new()
        .src("lib.js", "class Box {\n  impl() {}\n}\nfunction impl() {}\nexport { impl as alias, Box };\n")
        .method("lib.js", "Box", "impl", 2)
        .src("use.js", "import { alias } from './lib.js';\nalias();\n");
    assert_eq!(
        p.resolve("use.js", "use.js", "alias", EdgeKind::Calls)
            .map(|r| r.target_node_id),
        Some("function:lib.js:impl:4".to_string())
    );
    assert_eq!(
        p.call_edges("use.js", "use.js", "alias"),
        [(EdgeKind::Calls, "impl@lib.js".to_string())]
    );
}
