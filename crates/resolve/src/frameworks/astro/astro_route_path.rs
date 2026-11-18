//! A path under `src/pages/` as an Astro route path (fork 4fdda779 src/resolution/frameworks/astro.ts:197-220):
//! `blog/[slug].astro` -> `/blog/:slug`, `blog/[...path].astro` -> `/blog/*path`, `api/posts.ts` -> `/api/posts`,
//! `index.astro` -> `/`.

use regex::Regex;
use std::sync::LazyLock;

static EXTENSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\.(astro|ts|js|mjs)$").unwrap_or_else(|err| panic!("invalid Astro extension regex: {err}"))
});
static INDEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(^|/)index$").unwrap_or_else(|err| panic!("invalid Astro index regex: {err}"))
});
static REST_PARAM: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\[\.\.\.([^\]]+)\]").unwrap_or_else(|err| panic!("invalid Astro rest-param regex: {err}"))
});
static PARAM: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\[([^\]]+)\]").unwrap_or_else(|err| panic!("invalid Astro param regex: {err}"))
});

pub(super) fn astro_route_path(after_pages: &str) -> String {
    let without_ext = EXTENSION.replace(after_pages, "");
    // An index file maps to its parent path (index -> /, blog/index -> /blog).
    let without_index = INDEX.replace(&without_ext, "$1");
    let without_index = without_index.strip_suffix('/').unwrap_or(&without_index);
    let rest = REST_PARAM.replace_all(without_index, "*$1");
    let mut route = format!("/{}", PARAM.replace_all(&rest, ":$1"));
    if route != "/" && route.ends_with('/') {
        route.pop();
    }
    route
}
