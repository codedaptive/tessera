//! `DartMemo::clear` forgets the Dart library model, so libraries are worked out again from the files as they are now.

use super::library::in_same_dart_library;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;

/// A package whose `lib/main.dart` holds `lib/p.dart` as a part.
fn library_with_part() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file("pubspec.yaml", "name: app\n");
    ctx.add_file("lib/main.dart", "part 'p.dart';\n");
    ctx.add_file("lib/p.dart", "part of 'main.dart';\n");
    ctx
}

// Fork 4fdda779 dart-libraries.ts:398-400 (`clearDartLibraryMemos`), 792-796 (`inSameDartLibrary`).
#[test]
fn dart_memo_keeps_libraries_until_cleared() {
    let mut ctx = library_with_part();
    let memo = ExactNameMemo::default();
    assert!(in_same_dart_library("lib/main.dart", "lib/p.dart", &ctx, &memo));
    ctx.add_file("lib/main.dart", "void main() {}\n");
    memo.files.lock().unwrap().clear();
    assert!(in_same_dart_library("lib/main.dart", "lib/p.dart", &ctx, &memo));
    memo.files.lock().unwrap().clear();
    memo.dart.clear();
    assert!(!in_same_dart_library("lib/main.dart", "lib/p.dart", &ctx, &memo));
}
