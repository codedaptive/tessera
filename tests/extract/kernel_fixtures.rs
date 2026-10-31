//! One test per kernel language: its fixture against its golden.

use crate::golden_case::{assert_matches_golden, canon, extract_case, golden_path, CASES};
use tessera::extract::{extract_file, KernelError, KERNEL_LANGUAGES};
use tessera::shared::Language;

macro_rules! golden_tests {
    ($($name:ident => $language:expr),+ $(,)?) => {
        $(
            #[test]
            fn $name() {
                assert_matches_golden($language);
            }
        )+
    };
}

golden_tests! {
    typescript => Language::Typescript,
    tsx => Language::Tsx,
    javascript => Language::Javascript,
    jsx => Language::Jsx,
    java => Language::Java,
    python => Language::Python,
    go => Language::Go,
    c => Language::C,
    cpp => Language::Cpp,
    rust => Language::Rust,
    csharp => Language::Csharp,
    ruby => Language::Ruby,
    php => Language::Php,
    swift => Language::Swift,
    kotlin => Language::Kotlin,
    r => Language::R,
    lua => Language::Lua,
    luau => Language::Luau,
    scala => Language::Scala,
    dart => Language::Dart,
}

/// The fork blanks macros in these (its `preParse`) before the kernel sees them; without that they hold parse
/// errors, and the kernel defers.
#[test]
fn torture_files_needing_preparse_defer() {
    for (fixture, language) in [("torture.c", Language::C), ("torture.cpp", Language::Cpp), ("torture.hpp", Language::Cpp)] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/extract/fixtures").join(fixture);
        let content = std::fs::read_to_string(path).expect("fixture");
        match extract_file(fixture, &content, language) {
            Err(KernelError::Defer(message)) => assert!(message.starts_with("defer:"), "{fixture}: {message}"),
            other => panic!("{fixture}: expected a defer, got {:?}", other.map(|r| r.nodes.len())),
        }
    }
}

#[test]
fn every_kernel_language_has_a_case() {
    let cased: Vec<Language> = CASES.iter().map(|(l, _)| *l).collect();
    assert_eq!(cased, KERNEL_LANGUAGES.to_vec());
}

/// Rewrites every golden from the current extraction. Run on purpose only, after checking that a change in the
/// output is intended: `make zone-test-one DIR=tests/extract CARGO_TEST_ARGS="write_goldens -- --ignored"`.
#[test]
#[ignore]
fn write_goldens() {
    for (language, _) in CASES {
        let (fixture, result) = extract_case(language);
        let text = serde_json::to_string_pretty(&canon(&result)).expect("JSON") + "\n";
        std::fs::write(golden_path(&fixture), text).expect("write golden");
    }
}
