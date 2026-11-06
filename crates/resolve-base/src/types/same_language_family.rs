//! `same_language_family`: may a same-language reference resolve across these two languages?

use super::language_family::language_family;
use crate::shared::Language;

/// True when the languages are equal or share a family (fork `sameLanguageFamily`).
pub fn same_language_family(a: Language, b: Language) -> bool {
    if a == b {
        return true;
    }
    matches!((language_family(a), language_family(b)), (Some(fa), Some(fb)) if fa == fb)
}
