//! The fork's expected answers for the fuzzy last resort, through the whole pipeline (fuzzy-lexical-reach.test.ts's
//! indexed case, fuzzy-case-sensitivity.test.ts's Java case). Fuzzy matching runs only for Swift, Objective-C and Rust,
//! so these TypeScript and Java cases pass without reaching it: they pin the fork's answer against a wrong edge once
//! those languages get it. `match_fuzzy`'s own cases, fuzzy-lexical-reach's direct ones among them, are its unit tests.
//!
//! Not ported: fuzzy-case-sensitivity's two PHP cases. A call written in another case than the function
//! (`formatprice(10)` for `FormatPrice`) needs fuzzy matching to admit PHP and PHP's fuzzy filters, both with
//! resolve-php; the case-insensitive lookup (`shared_nodes_by_lower_name`) exists.

use crate::support::e2e::Graph;

#[test]
fn rit_a_builtin_method_call_never_lands_on_another_files_closure_of_its_name() {
    let graph = Graph::index(&[
        (
            "seed.ts",
            "export function readSeedState(raw: string): string {\n  function text(): string {\n    return raw.trim();\n  }\n  return text();\n}\n",
        ),
        (
            "fetch.ts",
            "export async function readOkText(settled: { value: Response }): Promise<string> {\n  // A chained receiver reaches the resolver as the bare method name.\n  return settled.value.text();\n}\n",
        ),
    ]);
    let edges = graph.edges();
    let calls_text = |from: &str| {
        edges
            .iter()
            .any(|e| e.starts_with(&format!("calls {from} -> ")) && e.contains("text (seed.ts:2)"))
    };
    assert!(!calls_text("readOkText"), "{edges:?}");
    assert!(calls_text("readSeedState"), "{edges:?}");
}

#[test]
fn rit_java_an_annotation_or_a_type_is_not_a_method_whose_name_differs_only_in_case() {
    let graph = Graph::index(&[
        (
            "src/main/java/app/CharPredicate.java",
            "package app;\npublic interface CharPredicate {\n  boolean test(char c);\n}\n",
        ),
        (
            "src/main/java/app/Request.java",
            "package app;\npublic class Request {\n  public Object cookieManager() { return null; }\n}\n",
        ),
        (
            "src/test/java/app/ParserTest.java",
            "package app;\nimport org.junit.jupiter.api.Test;\nimport java.net.CookieManager;\npublic class ParserTest {\n  @Test void parses() {\n    Object manager = new CookieManager();\n  }\n}\n",
        ),
    ]);
    let edges = graph.edges();
    let wrong: Vec<&String> = edges
        .iter()
        .filter(|e| e.contains("::test (") || e.contains("::cookieManager ("))
        .collect();
    assert!(wrong.is_empty(), "{edges:?}");
}
