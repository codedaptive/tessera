//! The Astro extractor: the fork's `AstroExtractor` (`src/extraction/astro-extractor.ts`). Crate-internal:
//! `extract_markup_file_with` is the caller.

mod astro_template_calls;
mod extract_astro;
mod find_frontmatter;
mod frontmatter;
pub(crate) use astro_template_calls::astro_template_calls;
pub(crate) use extract_astro::extract_astro;
pub(crate) use find_frontmatter::find_frontmatter;
pub(crate) use frontmatter::Frontmatter;
#[cfg(test)]
mod astro_template_calls_tests;
#[cfg(test)]
mod extract_astro_tests;
#[cfg(test)]
mod find_frontmatter_tests;
#[cfg(test)]
mod frontmatter_tests;
