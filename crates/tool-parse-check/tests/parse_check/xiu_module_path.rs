use ::tool_parse_check::handlers::xiu_module_path::answer_module_path;
use serde_json::{json, Value};

use crate::xiu_c_fixture::{assert_hash, json_answer, Repo};

fn check(file: &str, language: &str, path: Value, crate_name: Value, parent: Value, on_disk: bool) {
    let repo = Repo::new();
    let args = json!({"file": file, "language": language});
    let result = json_answer(answer_module_path(&repo.project, args.as_object().unwrap()));
    assert_eq!(result["file"], file);
    assert_eq!(result["language"], language);
    assert_eq!(result["module_path"], path, "{result}");
    assert_eq!(result["crate"], crate_name);
    assert_eq!(result["parent"], parent);
    assert!(result["indexState"].is_array());
    if on_disk { assert_hash(&result["hash"]); } else { assert_eq!(result["hash"], Value::Null); }
}

macro_rules! rows {
    ($(($name:ident, $file:expr, $language:expr, $path:expr, $krate:tt, $parent:tt, $disk:expr)),+ $(,)?) => {
        $(#[test] fn $name() { check($file, $language, json!($path), json!($krate), json!($parent), $disk); })+
    };
}

rows!(
    (zit_xiu_module_path_library_root, "src/lib.rs", "rust", "crate", "my_lib", null, true),
    (zit_xiu_module_path_nested, "src/a/b.rs", "rust", "crate::a::b", "my_lib", "src/a.rs", true),
    (zit_xiu_module_path_binary, "src/cli.rs", "rust", "crate::cli", null, "src/main.rs", true),
    (zit_xiu_module_path_new_nested, "src/a/new.rs", "rust", "crate::a::new", "my_lib", "src/a.rs", false),
    (zit_xiu_module_path_new_top, "src/new_top.rs", "rust", "crate::new_top", "my_lib", "src/lib.rs", false),
    (zit_xiu_module_path_python_module, "pkg/mod.py", "python", "pkg.mod", null, null, true),
    (zit_xiu_module_path_python_package, "pkg/__init__.py", "python", "pkg", null, null, true),
);

fn check_not_found(file: &str, language: &str) {
    let repo = Repo::new();
    let args = json!({"file": file, "language": language});
    let result = json_answer(answer_module_path(&repo.project, args.as_object().unwrap()));
    assert_eq!(result["module_path"], Value::Null);
    assert!(result["not_found"].as_str().is_some_and(|s| !s.is_empty()), "{result}");
    assert!(result["indexState"].is_array());
}

#[test]
fn zit_xiu_module_path_orphan() { check_not_found("src/orphan.rs", "rust"); }
#[test]
fn zit_xiu_module_path_wrong_language() { check_not_found("pkg/mod.py", "rust"); }
#[test]
fn zit_xiu_module_path_unsupported() {
    let repo = Repo::new();
    let args = json!({"file":"other.js", "language":"go"});
    let result = json_answer(answer_module_path(&repo.project, args.as_object().unwrap()));
    assert_eq!(result["unsupported"], "not supported for go yet");
    assert!(result["indexState"].is_array(), "{result}");
    assert_eq!(result.as_object().unwrap().len(), 2, "{result}");
}
