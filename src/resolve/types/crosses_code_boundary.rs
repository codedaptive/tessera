//! `crosses_code_boundary`: do these two languages belong to different code families?

use super::code_family::code_family;
use crate::shared::Language;

/// True when both are code languages of different families (fork `crossesCodeBoundary`); config and markup never
/// cross.
pub fn crosses_code_boundary(a: Language, b: Language) -> bool {
    matches!((code_family(a), code_family(b)), (Some(fa), Some(fb)) if fa != fb)
}
