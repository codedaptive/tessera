//! `parse_input`: the grammar, text and encoding the indexer parses a file with.

use super::UnsupportedReason;
use ::extract_base::tree_sitter::{LanguageExtractor, ParseEncoding};
use ::extract_base::KERNEL_LANGUAGES;
use ::shared::Language;
use std::borrow::Cow;

/// The grammar, the text and the encoding the indexer parses `content` (the text of `path`) with as `language`,
/// routed as `extract_language_source_with` and `extract_markup_file_with` route it: a kernel language takes its
/// kernel grammar and `pre_parse`'s text in UTF-8; a grammar-walker language takes its extractor's grammar and
/// pre-parse hook in UTF-16, the walker's input. `Err(SeveralTrees)` for a file the indexer reads through a route
/// of its own, `Err(NotParsed)` for a language it parses no tree for.
pub(crate) fn parse_input<'a>(
    path: &str,
    content: &'a str,
    language: Language,
) -> Result<(::tree_sitter::Language, Cow<'a, str>, ParseEncoding), UnsupportedReason> {
    if KERNEL_LANGUAGES.contains(&language) {
        let grammar = ::kernel::langs::grammar_for(language.as_str()).ok_or(UnsupportedReason::NotParsed)?;
        let text = ::extract_preparse::preparse::pre_parse(path, content, language);
        return Ok((grammar, text, ParseEncoding::Utf8));
    }
    if let Some(extractor) = walker_extractor(language, path, content) {
        return Ok((extractor.grammar(), extractor.hooks().pre_parse(content, path), ParseEncoding::Utf16));
    }
    // Pascal, CFML and CFScript reach here only as a Delphi form, tag-based CFML or tag-based CFScript:
    // `walker_extractor` took the rest.
    match language {
        Language::Svelte
        | Language::Vue
        | Language::Astro
        | Language::Razor
        | Language::Liquid
        | Language::Xml
        | Language::Pascal
        | Language::Cfml
        | Language::Cfscript => Err(UnsupportedReason::SeveralTrees),
        _ => Err(UnsupportedReason::NotParsed),
    }
}

/// The grammar-walker extractor `extract_markup_file_with` walks `language` with; for bare-script CFML, the
/// cfscript extractor `extract_cfml` hands the whole file to.
fn walker_extractor(language: Language, path: &str, content: &str) -> Option<Box<dyn LanguageExtractor>> {
    let extractor: Box<dyn LanguageExtractor> = match language {
        Language::Arkts => Box::new(::extract_arkts::arkts::ArktsExtractor::default()),
        Language::Cobol => Box::new(crate::cobol::CobolExtractor),
        Language::Erlang => Box::new(::extract_erlang::erlang::ErlangExtractor::default()),
        Language::Nix => Box::new(::extract_nix::nix::NixExtractor::default()),
        Language::Pascal if !::extract_pascal::dfm::is_form_path(path) => Box::new(::extract_pascal::pascal::PascalExtractor),
        Language::Solidity => Box::new(::extract_solidity::solidity::SolidityExtractor::default()),
        Language::Terraform => Box::new(::extract_terraform::terraform::TerraformExtractor::default()),
        Language::Vbnet => Box::new(crate::vbnet::VbnetExtractor),
        Language::Objc => Box::new(::extract_objc::objc::ObjcExtractor::default()),
        Language::Cfquery => Box::new(::extract_cfml::cfquery::CfqueryExtractor::default()),
        Language::Cfml | Language::Cfscript if ::extract_cfml::cfml::is_bare_script_cfml(content) => {
            Box::new(::extract_cfml::cfscript::CfscriptExtractor)
        }
        _ => return None,
    };
    Some(extractor)
}
