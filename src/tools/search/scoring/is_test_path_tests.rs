//! `is_test_path`: the fork's `__tests__/is-test-file.test.ts` (isTestPath, and isTestFile on the same paths).

use crate::tools::search::scoring::{is_test_file, is_test_path};

fn both(paths: &[&str], expected: bool) {
    for p in paths {
        assert_eq!(is_test_path(p), expected, "is_test_path {p}");
        assert_eq!(is_test_file(p), expected, "is_test_file {p}");
    }
}

#[test]
fn flags_googles_unittest_named_files() {
    both(
        &[
            "src/google/protobuf/wire_format_unittest.cc",
            "src/google/protobuf/wire_format_unittest.h",
            "src/compiler/register-allocator-unittest.cpp",
            "lib/parser.unittest.js",
            "tools/run_all_unittests.cc",
            "build/android/pylib/device_unittest.py",
        ],
        true,
    );
}

#[test]
fn does_not_flag_a_file_merely_named_unittest() {
    both(&["cmd/promtool/unittest.go", "Lib/unittest/case.py"], false);
}

#[test]
fn flags_everything_in_a_unittests_or_foo_unittest_directory() {
    both(
        &[
            "llvm/unittests/ADT/CountCopyAndMove.h",
            "unittests/ADT/FoldingSet.cpp",
            "clang-tools-extra/clangd/unittests/Annotations.cpp",
            "src/client/windows/unittests/dump_analysis.cc",
            "src/dcheck_unittest/glog_dcheck.cc",
            "src/includes_unittest/glog_includes_logging.cc",
            "tools/net-unittests/fake_socket.py",
        ],
        true,
    );
}

#[test]
fn does_not_flag_a_bare_unittest_directory() {
    both(
        &[
            "Lib/unittest/mock.py",
            "Lib/unittest/__init__.py",
            "third-party/unittest/googletest/src/gtest.cc",
            "unittest2/case.py",
        ],
        false,
    );
}

#[test]
fn an_example_is_no_test_path_but_is_a_test_file() {
    assert!(!is_test_path("examples/basic/src/index.ts"));
    assert!(is_test_file("examples/basic/src/index.ts"));
}

#[test]
fn reads_word_characters_as_ascii() {
    // `[\w.]+[-_]test/`: a non-ASCII letter is not a word character in the fork's regex.
    assert!(is_test_path("core/data-test/a.kt"));
    assert!(!is_test_path("core/é-test/a.kt"));
}
