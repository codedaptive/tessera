use super::astro_framework::AstroFramework;
use crate::frameworks::FrameworkResolver;

// Fork astro.ts:28-29.
#[test]
fn zut_name_is_astro() {
    assert_eq!(AstroFramework.name(), "astro");
}

// Fork astro.ts:28-160.
#[test]
fn zut_languages_are_unrestricted() {
    assert_eq!(AstroFramework.languages(), None);
}
