use super::{extract_markup_file, KernelError, FILE_LEVEL_LANGUAGES, KERNEL_LANGUAGES, TS_SIDE_LANGUAGES};
use crate::shared::{ExtractionResult, Language, NodeKind};

/// The languages with a hand-written extractor here.
const HANDLED: [Language; 5] = [Language::Svelte, Language::Vue, Language::Astro, Language::Razor, Language::Xml];

#[test]
fn file_level_languages_give_an_empty_result() {
    // The fork's file-level branch: no nodes (not even a file node), no edges, references or errors, duration 0.
    for (language, path, text) in
        [(Language::Yaml, "app.yaml", "name: test\n"), (Language::Twig, "view.twig", "{{ title }}\n"), (Language::Properties, "application.properties", "server.port=8080\n")]
    {
        assert_eq!(extract_markup_file(path, text, language), Ok(ExtractionResult::default()), "{language}");
    }
}

#[test]
fn xml_goes_through_the_mybatis_extractor() {
    let xml = "<mapper namespace=\"com.example.FooDao\"><select id=\"findAll\">SELECT * FROM foo</select></mapper>\n";
    let result = extract_markup_file("src/main/resources/FooMapper.xml", xml, Language::Xml).unwrap_or_default();
    let kinds: Vec<NodeKind> = result.nodes.iter().map(|n| n.kind).collect();
    assert_eq!(kinds, [NodeKind::File, NodeKind::Method]);
    assert_eq!(result.nodes[1].qualified_name, "com.example.FooDao::findAll");
    let plain = extract_markup_file("pom.xml", "<project><artifactId>demo</artifactId></project>\n", Language::Xml).unwrap_or_default();
    assert_eq!(plain.nodes.len(), 1);
}

#[test]
fn the_languages_not_handled_here_are_not_markup() {
    let handled = |l: &Language| HANDLED.contains(l) || FILE_LEVEL_LANGUAGES.contains(l);
    let others = TS_SIDE_LANGUAGES.iter().filter(|l| !handled(l)).chain(KERNEL_LANGUAGES.iter()).copied();
    for language in others.chain([Language::Unknown]) {
        assert_eq!(extract_markup_file("a.x", "x", language), Err(KernelError::NotMarkup(language)));
    }
}
