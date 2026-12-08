use ::index::{index_repo, IndexOptions};
use ::search::search::corpus::SearchWriter;
use ::server_core::protocol::ToolResult;
use ::shared::test_support::TempDir;
use ::store::{location::database_path, Store};
use ::tool_support::project::IndexedProject;
use serde_json::Value;

pub struct Repo {
    pub dir: TempDir,
    pub project: IndexedProject,
}

impl Repo {
    pub fn new() -> Self {
        let dir = TempDir::new("xiu-c");
        for (path, text) in [
            ("Cargo.toml", "[package]\nname = \"my-lib\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
            ("src/lib.rs", "pub mod a;\n"),
            ("src/a.rs", "pub mod b;\n"),
            ("src/a/b.rs", "pub fn b() {}\n"),
            ("src/main.rs", "mod cli;\nfn main() {}\n"),
            ("src/cli.rs", "fn cli() {}\n"),
            ("src/orphan.rs", "fn orphan() {}\n"),
            ("pkg/__init__.py", ""),
            ("pkg/mod.py", "from ..pkg import a, b as c\nimport a.b, c as d\n"),
            ("imports.rs", "use a::{b::C, d::{E, F as G}, self};\nuse regex;\n"),
            ("other.js", "export function f() {}\n"),
        ] {
            let full = dir.path.join(path);
            std::fs::create_dir_all(full.parent().unwrap()).unwrap();
            std::fs::write(full, text).unwrap();
        }
        let db = database_path(&dir.path);
        let store = Store::open_writer(&db).unwrap();
        let mut sidecar = SearchWriter::open(&db).unwrap();
        let options = IndexOptions { threads: 1, ..IndexOptions::default() };
        assert!(index_repo(&dir.path, &store, &options, &mut sidecar, &mut |_| {}, None).unwrap().success);
        store.close().unwrap();
        let project = IndexedProject::open(&dir.path).unwrap();
        Self { dir, project }
    }
}

pub fn json_answer(result: ToolResult) -> Value {
    assert!(!result.is_error, "{}", result.content[0].text);
    serde_json::from_str(&result.content[0].text).unwrap()
}

pub fn assert_hash(value: &Value) {
    let hash = value.as_str().unwrap();
    assert_eq!(hash.len(), 64);
    assert!(hash.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)));
}
