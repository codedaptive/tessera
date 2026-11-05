//! Corpus answers were made with fork-batch.js using packaged codegraph 1.6.2-sm.12 at 4fdda779.
use serde_json::Value;
use tessera::extract::extract_from_source;
use tessera::shared::Language;

// slow: extracts and compares 104 corpus files against their fork answers.
#[test]
#[ignore = "reads the 104 deferred mootx01-ce files and their fork answers under workcrews/extract/scratchpad/defer-fallback"]
fn defer_fallback_corpus_compares_fork_answers() {
    let scratch = "/Users/bob/devlop/team-tessera/workcrews/extract/scratchpad";
    let list = std::fs::read_to_string(format!("{scratch}/defer-fallback/defer-list.txt")).unwrap();
    let mut totals = (0, 0, 0, 0, 0, 0);
    let mut failures = Vec::new();
    for path in list.lines().filter(|line| !line.is_empty()) {
        totals.0 += 1;
        let language = match path.rsplit('.').next().unwrap() {
            "swift" => Language::Swift, "rs" => Language::Rust, "h" => Language::C,
            "metal" => Language::Cpp, other => panic!("unknown extension: {other}"),
        };
        let source = std::fs::read_to_string(format!("{scratch}/defer-fallback/corpus/{path}")).unwrap();
        let golden: Value = serde_json::from_str(&std::fs::read_to_string(format!("{scratch}/defer-fallback/fork-answers/corpus/{}.json", path.replace('/', "__"))).unwrap()).unwrap();
        match std::panic::catch_unwind(|| extract_from_source(path, &source, language, &[])) {
            Ok(Ok(result)) => {
                totals.1 += 1;
                totals.2 += result.nodes.len(); totals.3 += result.edges.len(); totals.4 += result.unresolved_references.len();
                let actual = crate::defer_fallback::full_result(&result);
                if actual == golden { totals.5 += 1; println!("{path}: ok match"); continue; }
                println!("{path}: ok mismatch");
                for key in ["nodes", "edges", "unresolvedReferences", "errors"] {
                    let a = actual[key].as_array().unwrap(); let b = golden[key].as_array().unwrap();
                    for i in (0..a.len().max(b.len())).filter(|&i| a.get(i) != b.get(i)).take(5) {
                        println!("  {key}[{i}]: actual {:?}; fork {:?}", a.get(i), b.get(i));
                    }
                }
            }
            Ok(Err(err)) => {
                let status = if matches!(err, tessera::extract::KernelError::Defer(_)) { "defer" } else { "err" };
                println!("{path}: {status} mismatch: {err}");
                failures.push(path);
            }
            Err(_) => {
                println!("{path}: panic mismatch");
                failures.push(path);
            }
        }
    }
    println!("files={} ok={} nodes={} edges={} refs={} exact={}", totals.0, totals.1, totals.2, totals.3, totals.4, totals.5);
    assert_eq!(totals.0, 104, "corpus file count");
    assert!(failures.is_empty(), "extraction failures: {failures:?}");
}
