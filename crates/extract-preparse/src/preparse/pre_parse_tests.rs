use super::pre_parse;
use crate::shared::Language;

#[test]
fn csharp_blanks_its_conditional_directives() {
    let src = "class A {\n#if X\n  void F() {}\n#endif\n}\n";
    assert_eq!(pre_parse("A.cs", src, Language::Csharp), "class A {\n     \n  void F() {}\n      \n}\n");
}

#[test]
fn a_language_without_a_hook_reads_its_source_as_written() {
    let src = "#if X\nfoo\n#endif\n";
    for language in [Language::Java, Language::Python, Language::Go] {
        assert_eq!(pre_parse("a.x", src, language), src);
    }
}
