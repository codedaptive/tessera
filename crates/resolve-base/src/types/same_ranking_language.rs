//! `same_ranking_language`: does name matching rank these two languages as one?

use ::shared::Language;

/// True when the languages are equal or both are C, C++ or Objective-C (fork `sameRankingLanguage`,
/// `name-matcher.ts:181-194`). Those three share one table of names: a C function is called by its bare name from
/// C++ and Objective-C alike, and a `.h` file is C, C++ or Objective-C only as far as sniffing its text can tell.
/// Other families keep the language itself, since their files reach each other's names through imports.
pub fn same_ranking_language(a: Language, b: Language) -> bool {
    a == b || (is_c_linked(a) && is_c_linked(b))
}

fn is_c_linked(language: Language) -> bool {
    matches!(language, Language::C | Language::Cpp | Language::Objc)
}
