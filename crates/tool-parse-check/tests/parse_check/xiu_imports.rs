use ::tool_parse_check::handlers::xiu_imports::answer_imports;
use serde_json::{json, Value};

use crate::xiu_c_fixture::{assert_hash, json_answer, Repo};

fn check(file: &str, imports: Value) {
    let repo = Repo::new();
    let args = json!({"file": file});
    let result = json_answer(answer_imports(&repo.project, args.as_object().unwrap(), None));
    assert_eq!(result["file"], file);
    assert_hash(&result["hash"]);
    assert_eq!(result["stale"], false);
    assert_eq!(result["imports"], imports);
    assert!(result["indexState"].is_array());
}

macro_rules! rows {
    ($(($name:ident, $file:expr, $imports:expr)),+ $(,)?) => {
        $(#[test] fn $name() { check($file, $imports); })+
    };
}
rows!(
    (zit_xiu_imports_rust, "imports.rs", json!([
        {"line":1,"text":"use a::{b::C, d::{E, F as G}, self};","names":["b::C","d::E","d::F as G","self"],"from":"a"},
        {"line":2,"text":"use regex;","names":["regex"],"from":""}
    ])),
    (zit_xiu_imports_python, "pkg/mod.py", json!([
        {"line":1,"text":"from ..pkg import a, b as c","names":["a","b as c"],"from":"..pkg"},
        {"line":2,"text":"import a.b, c as d","names":["a.b","c as d"],"from":null}
    ])),
);

#[test]
fn zit_xiu_imports_stale() {
    let repo = Repo::new();
    std::fs::write(repo.dir.path.join("pkg/mod.py"), "import changed\n").unwrap();
    let args = json!({"file":"pkg/mod.py"});
    let result = json_answer(answer_imports(&repo.project, args.as_object().unwrap(), None));
    assert_eq!(result["file"], "pkg/mod.py");
    assert_eq!(result["hash"], "6cd2496379a7718b033ab28a6587b1f6bacd9528746180da8c4bc8ae3d5aa8e8");
    assert_eq!(result["stale"], true);
    assert_eq!(result["imports"], json!([]));
    assert!(result["indexState"].is_array());
}

#[test]
fn zit_xiu_imports_unsupported() {
    let repo = Repo::new();
    let args = json!({"file":"other.js"});
    assert_eq!(json_answer(answer_imports(&repo.project, args.as_object().unwrap(), None)), json!({"unsupported":"not supported for javascript yet"}));
}
