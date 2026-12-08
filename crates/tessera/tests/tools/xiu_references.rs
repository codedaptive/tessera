use serde_json::{json, Value};
use ::tool_orphans::handlers::references::answer_references;

use crate::xiu_b_fixture::{answer, assert_files, repo};

fn check_references(id: &str, files: &[&str], expected: &[Value], no_place: (&str, u32)) {
    let repo = repo();
    let result = answer(&repo, answer_references, json!({"symbol": id, "format": "json"}));
    assert_eq!(result["id"], id);
    let places = result["places"].as_array().unwrap();
    for place in expected {
        assert!(places.contains(place), "missing {place} in {result}");
    }
    let (file, line) = no_place;
    assert!(!places.iter().any(|p| p["file"] == file && p["line"] == line), "{result}");
    let positions: Vec<_> = places.iter().map(|p| (p["file"].as_str().unwrap(), p["line"].as_u64().unwrap(), p["col"].as_u64().unwrap())).collect();
    assert!(positions.windows(2).all(|pair| pair[0] < pair[1]), "{result}");
    assert_files(&result, files);
    if id == "src/a.rs::helper" {
        let file = result["files"].as_array().unwrap().iter().find(|f| f["file"] == "src/a.rs").unwrap();
        assert_eq!(file["hash"], "a71b4e7011437e954f1cfc5443b63234e9ed04e5d54c5544ca44734131686b74");
    }
}

#[test]
fn zit_xiu_references_stale_file_omits_places() {
    let repo = repo();
    std::fs::write(repo.root().join("src/b.rs"), "use crate::a::helper as h;\n// moved\npub fn caller() { h(); }\n").unwrap();
    let result = answer(&repo, answer_references, json!({"symbol":"src/a.rs::helper", "format":"json"}));
    let files = result["files"].as_array().unwrap();
    let stale = files.iter().find(|file| file["file"] == "src/b.rs").unwrap();
    assert_eq!(stale["stale"], true);
    assert_eq!(stale["hash"], "d3073a400d312ed3d783ad0061b131beca1b2913eb20fa2278266c98bb2f04ef");
    assert!(!result["places"].as_array().unwrap().iter().any(|place| place["file"] == "src/b.rs"));
    assert_eq!(result["completeness"]["complete"], false);
    assert!(result["completeness"]["reasons"].as_array().unwrap().iter().any(|r| r["kind"] == "stale"));
}

macro_rules! rows {
    ($(($test:ident, $id:expr, $files:expr, $expected:expr, $no_place:expr)),+ $(,)?) => {
        $(#[test] fn $test() { check_references($id, $files, &$expected, $no_place); })+
    };
}

rows!(
    (zit_xiu_references_rust, "src/a.rs::helper", &["src/a.rs", "src/b.rs", "src/tests.rs"], [
        json!({"file":"src/a.rs","line":1,"col":7,"end_col":13,"kind":"definition","verified":true}),
        json!({"file":"src/a.rs","line":2,"col":15,"end_col":21,"kind":"use","verified":true}),
        json!({"file":"src/tests.rs","line":6,"col":8,"end_col":14,"kind":"use","verified":false})
    ], ("src/b.rs", 1)),
    (zit_xiu_references_python, "m.py::helper", &["alias.py", "m.py", "test_m.py"], [
        json!({"file":"m.py","line":1,"col":4,"end_col":10,"kind":"definition","verified":true}),
        json!({"file":"m.py","line":2,"col":10,"end_col":16,"kind":"use","verified":true}),
        json!({"file":"alias.py","line":1,"col":14,"end_col":20,"kind":"import","verified":true}),
        json!({"file":"test_m.py","line":2,"col":9,"end_col":15,"kind":"test-name","verified":true}),
        json!({"file":"test_m.py","line":3,"col":4,"end_col":10,"kind":"use","verified":true})
    ], ("alias.py", 3)),
);
